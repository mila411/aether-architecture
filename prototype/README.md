# The original messaging experiment

This is where Aether Architecture began. The [research workspace](../research/) grew out of a question about what remains between services when nobody is listening. The transport below implements explicit software delivery policies. Experiments with an evolving optical medium live [one directory up](../).

This directory is a separate Cargo workspace. Start here from the checkout root.

```sh
cd prototype
```

## Communication experiments

**A publisher names a frequency. The medium decides which waves can still be heard.** A service can join a running system by subscribing to a channel pattern. Publishers need no recipient names, addresses, discovery calls or subscriber counts.

The `aether-core` crate implements a lossy communication medium for microservices. A newer, stronger reading can displace a fading reading. Two signals with opposing phases can cancel. A slow listener can lose access to an unread value even after a fast listener has read it. These are delivery policies. The optical model in `aether-optics` retains the field through interference and keeps observation separate from propagation.

[Delivery model](ARCHITECTURE.md) · [Core](aether-core/src/aether.rs) · [Interference](aether-core/src/field.rs) · [Trust boundaries](#security-boundaries) · [Validation plan](../docs/notes/VALIDATION.md)

## Try the medium locally

Use a recent Rust toolchain with Cargo. These experiments run in a single process with no broker, certificate files or external services.

```sh
cargo run --locked -p aether-core --example field_demo
cargo run --locked -p aether-core --example capture_sweep
cargo run --locked -p aether-core --example hopping_demo
```

The first experiment emits four waves. A temperature reading of 22 displaces 19. Two vibration readings cancel at opposite phases. Only one reading reaches the observer.

```text
room.temperature {"reading":22} amplitude=0.855
released=1 suppressed=3
```

The second experiment checks 16 predictions against actual delivery. The third demonstrates deterministic time-slot channel selection. Frequency hopping is predictable and provides no confidentiality.

## Publish without addressing a service

```rust
use aether_core::{Aether, Channel, Vibrator, Wave};
use serde_json::json;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let medium = Aether::default();
    let mut listener = medium.try_subscribe(&Channel::new("room.*")).await?;
    let sensor = Vibrator::create("sensor", &medium).await;

    for (reading, strength) in [(19, 0.15), (22, 0.90)] {
        sensor.emit(
            Wave::builder("room.temperature")
                .interference_key("room-7")
                .amplitude(strength)
                .payload(json!({ "reading": reading }))
                .build(),
        ).await?;
    }

    medium.flush().await?;
    let wave = listener.try_recv()?;
    assert_eq!(wave.payload()["reading"], 22);
    Ok(())
}
```

- A concrete channel uses nonempty dot-separated tokens containing ASCII letters, digits, underscores or hyphens. A subscription of `room.*` matches one child token. A standalone `*` observes every channel.
- Only waves with the **same exact channel and interference key** compete. An omitted key is its own group. Use a different key per entity when independent updates share a channel.
- `emit().await` acknowledges processing by the medium. A wave may expire, be suppressed, or still be waiting. `flush().await` waits for preceding outgoing windows, reports deferred publication failures, flushes the broker connection and syncs the optional journal. It cannot confirm application processing. Keep the runtime alive through shutdown.
- `Subscription::recv` reports lag and closure. `Vibrator::receive` waits across patterns, skips its own source, suppresses overlapping pattern copies and applies the service noise floor.
- Prefer `try_new`, `try_subscribe` and `try_resonate_on` for fallible configuration. Their convenience counterparts panic on setup failures.

## Run the three sample processes

The executable configuration in [config/default.toml](config/default.toml) uses a localhost NATS server, mutual TLS, an encryption key and publisher signatures. The library default is in-process. Use OpenSSL with Ed25519 support, Bash and a local `nats-server`. Stay in the prototype directory so the examples find their configuration.

```sh
# Generate a disposable 30-day CA and certificates, a group key and signing keys once.
bash scripts/gen_tls_certs.sh

# Terminal 1
nats-server -c config/nats-tls.conf

# Optional round trip over two independent connections
cargo run --locked -p aether-core --example tls_demo

# Terminals 2, 3 and 4, in order
cargo run --locked --bin gateway
cargo run --locked --bin service-beta
cargo run --locked --bin service-alpha
```

Wait for the gateway and Beta to subscribe before starting Alpha. Alpha emits a synthetic order. Beta checks its local inventory, then emits an availability result and a confirmation. Alpha emits a simulated payment request. There is no payment provider or transaction. The gateway observes the flow, and the services continue without it. Stop each process with Ctrl-C.

The generator refuses to overwrite an existing directory. Keep old keys if an existing journal needs them. The sample shares a local client certificate and places all credentials under `certs/` for development. In a deployment, isolate the broker's files, issue separate client identities and give each publisher only its own private signing key. A receive-only gateway needs no signing key.

## Tune delivery

| Setting | Default | Effect |
| --- | ---: | --- |
| `attenuation_factor` | 0.95 | Amplitude multiplier per emission |
| `decay_time_ms` | 60000 | Time for amplitude to fall to 1/e |
| `min_amplitude` | 0.01 | A wave at or below this floor disappears |
| `max_age_ms` / `max_propagation` | 300000 / 10 | Hard time and hop limits |
| `interference_window_ms` | 20 | Holdback per medium, once at origin and again at NATS ingress |
| `capture_ratio` | 2.0 | Minimum newer-to-older amplitude ratio for capture |
| `capture_unread` | true | Revoke weaker unread queue copies and filter recovery |
| `channel_buffer_size` | 1000 | Entry bound per interference field and requested broadcast capacity per pattern |
| `max_pending_bytes` | 16777216 | Ciphertext budget per interference field, excluding released queues |
| `clock_skew_ms` | 2000 | Accepted future timestamp tolerance |
| `replay_capacity` | 65536 | Maximum live received IDs per process and medium |

Set the window to zero for immediate release. Disable `capture_unread` separately to keep prior queued records. With `enable_physics = false`, attenuation and interference stop. Age, hop, authorization, size and amplitude limits remain active.

Applications load TOML defaults, environment-specific and service files, then `AETHER_CONFIG` and nested environment overrides such as `AETHER__AETHER__CAPTURE_RATIO=3`. The sample watcher reports changed configuration. Restart services to apply new policies and credentials. OTLP tracing is opt-in with `--features otlp`. The optional allocator uses `--features jemalloc`.

## Security boundaries

The table describes the ordinary `Aether` transport. `SpatialAether` is a separate experiment. Its mode vectors contain recoverable message data and its checksum only detects decoding errors.

| Stage | Protection | Limit |
| --- | --- | --- |
| Before release | Each pending wave has a random, memory-only encryption key. Cancellation discards its key and ciphertext. | The publisher already knows the value. No guarantee of complete process-memory erasure. |
| Unread queues | A separate sealed record is shared across matching subscriptions. Revocation drops the remaining local key. | A reader that has opened the record keeps its copy. |
| NATS | Mutual TLS, Ed25519 signatures, and ChaCha20-Poly1305 over the entire signed wave. The fixed subject is `aether.v1.waves`. | Every group-key holder can decrypt traffic. Message sizes, timing and connections remain observable. |
| Optional sled journal | Encrypted outgoing records bound to their indices and encrypted checkpoints. Recovery rechecks policy and visibility. | Previously released records remain decryptable with the key. There is no automatic compaction, rollback protection or retroactive key destruction. |

**Use this for replaceable state, measurements and simulations.** It intentionally loses information. There is no durable consumer acknowledgement or globally agreed order. Do not rely on it as the sole record of a financial transaction, audit event or irreversible command. The design has no independent security audit or military certification.

NATS refuses incomplete TLS configuration, missing group keys and absent publisher trust data. Receivers authenticate the source and validate fields before interference. A full replay cache rejects new IDs until entries expire. Replay memory resets on restart. A trusted publisher can still choose high amplitudes. Configure separate trust domains for unrelated participants.

### Changes from the original prototype

The NATS protocol and journal format changed. Plain JSON subjects, unsecured NATS connections and old plaintext logs are unsupported. Start with a fresh storage path and preserve any old data separately. The local `auth_token` is never serialized. Use `WaveStore::open(path, key_path)` for explicit journal access and the `Subscription` wrapper for raw receives. See the [design and operational limits](ARCHITECTURE.md) for details.

## Verify

```sh
cargo test --locked --workspace
cargo test --locked --workspace --all-features --all-targets
cargo clippy --locked --workspace --all-features --all-targets -- -D warnings
cargo fmt --all -- --check

# Separate localhost integration test with disposable keys and a private broker
cargo test -p aether-core --test nats_mtls -- --ignored --nocapture
```

The integration test requires a local loopback port, NATS and OpenSSL. It starts and stops its own broker and does not use the sample credentials. No paid services are required.

The [original run log](.github/image/logs.png) predates the current transport. Use the examples above for new measurements.

## License

MIT
