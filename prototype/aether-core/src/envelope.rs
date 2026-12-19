//! Authenticated records. Each sealing key is used for exactly one message.
//! A staging key is random and never wrapped by the long-lived group key.

use crate::{AetherConfig, AetherError, Result, Wave};
use ring::{
    aead::{Aad, LessSafeKey, Nonce, UnboundKey, CHACHA20_POLY1305, NONCE_LEN},
    hkdf,
    rand::{SecureRandom, SystemRandom},
    signature::{Ed25519KeyPair, KeyPair, UnparsedPublicKey, ED25519},
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::value::RawValue;
use std::{collections::HashMap, fs, io::Read, path::Path, sync::Arc};
use zeroize::Zeroizing;

const MAGIC: &[u8; 4] = b"AET1";
const KEY_LEN: usize = 32;
const STAGING: &[u8] = b"aether/pending/v1";
pub(crate) const SUBJECT: &str = "aether.v1.waves";

type Secret = Zeroizing<[u8; KEY_LEN]>;

fn random() -> Result<Secret> {
    let mut bytes = Secret::default();
    SystemRandom::new()
        .fill(bytes.as_mut())
        .map_err(|_| AetherError::ProtectionFailed)?;
    Ok(bytes)
}

fn key(secret: &Secret) -> Result<LessSafeKey> {
    UnboundKey::new(&CHACHA20_POLY1305, secret.as_ref())
        .map(LessSafeKey::new)
        .map_err(|_| AetherError::ProtectionFailed)
}

// This nonce is only used with a fresh random or per-record derived key.
fn nonce() -> Nonce {
    Nonce::assume_unique_for_key([0; NONCE_LEN])
}

fn seal(secret: &Secret, domain: &[u8], value: &impl Serialize) -> Result<Vec<u8>> {
    let mut body = serde_json::to_vec(value).map_err(|_| AetherError::ProtectionFailed)?;
    key(secret)?
        .seal_in_place_append_tag(nonce(), Aad::from(domain), &mut body)
        .map_err(|_| AetherError::ProtectionFailed)?;
    Ok(body)
}

fn open<T: DeserializeOwned>(secret: &Secret, domain: &[u8], body: &mut [u8]) -> Result<T> {
    let plaintext = key(secret)?
        .open_in_place(nonce(), Aad::from(domain), body)
        .map_err(|_| AetherError::ProtectionFailed)?;
    serde_json::from_slice(plaintext).map_err(|_| AetherError::ProtectionFailed)
}

pub(crate) struct Staged {
    secret: Box<Secret>,
    ciphertext: Zeroizing<Vec<u8>>,
}

impl Staged {
    pub fn new(wave: &Wave) -> Result<Self> {
        let secret = Box::new(random()?);
        let ciphertext = Zeroizing::new(seal(&secret, STAGING, wave)?);
        Ok(Self { secret, ciphertext })
    }

    pub fn len(&self) -> usize {
        self.ciphertext.len()
    }

    pub fn read(&self) -> Result<Wave> {
        open(&self.secret, STAGING, &mut self.ciphertext.clone())
    }

    pub fn release(mut self) -> Result<Wave> {
        open(&self.secret, STAGING, &mut self.ciphertext)
    }
}

pub(crate) struct GroupKey(Secret);

impl GroupKey {
    pub fn load(path: &Path) -> Result<Self> {
        let mut bytes = Secret::default();
        let mut file = std::fs::File::open(path)
            .map_err(|_| AetherError::ValidationFailed("cannot open wave key file".into()))?;
        if file.read_exact(bytes.as_mut()).is_err() || !matches!(file.read(&mut [0]), Ok(0)) {
            return Err(AetherError::ValidationFailed(
                "wave key must contain exactly 32 binary bytes".into(),
            ));
        }
        Ok(Self(bytes))
    }

    fn derive(&self, salt: &[u8], domain: &[u8]) -> Result<Secret> {
        let prk = hkdf::Salt::new(hkdf::HKDF_SHA256, salt).extract(self.0.as_ref());
        let mut secret = Secret::default();
        prk.expand(&[MAGIC, domain], &CHACHA20_POLY1305)
            .and_then(|okm| okm.fill(secret.as_mut()))
            .map_err(|_| AetherError::ProtectionFailed)?;
        Ok(secret)
    }

    pub fn encode(&self, domain: &[u8], value: &impl Serialize) -> Result<Vec<u8>> {
        let salt = random()?;
        let secret = self.derive(salt.as_ref(), domain)?;
        let ciphertext = seal(&secret, domain, value)?;
        Ok([MAGIC.as_slice(), salt.as_ref(), &ciphertext].concat())
    }

    pub fn decode<T: DeserializeOwned>(&self, domain: &[u8], record: &[u8]) -> Result<T> {
        let data = record
            .strip_prefix(MAGIC)
            .ok_or(AetherError::ProtectionFailed)?;
        let (salt, ciphertext) = data
            .split_at_checked(KEY_LEN)
            .ok_or(AetherError::ProtectionFailed)?;
        let secret = self.derive(salt, domain)?;
        open(&secret, domain, &mut Zeroizing::new(ciphertext.to_vec()))
    }
}

// RawValue preserves exactly the signed JSON bytes, including floating-point
// representations. Both the signature and the source are inside the envelope.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Signed {
    wave: Box<RawValue>,
    signature: Vec<u8>,
}

pub(crate) struct Wire {
    group: Arc<GroupKey>,
    signer: Option<Ed25519KeyPair>,
    trusted: HashMap<String, [u8; 32]>,
}

impl Wire {
    pub fn new(config: &AetherConfig, group: Arc<GroupKey>) -> Result<Self> {
        let mut trusted = HashMap::new();
        for (source, path) in &config.trusted_sources {
            let public: [u8; 32] = fs::read(path)
                .ok()
                .and_then(|v| v.try_into().ok())
                .ok_or_else(|| {
                    AetherError::ValidationFailed("invalid publisher public key file".into())
                })?;
            if trusted.values().any(|other| other == &public) {
                return Err(AetherError::ValidationFailed(
                    "each publisher needs a unique public key".into(),
                ));
            }
            trusted.insert(source.clone(), public);
        }
        let signer = if let Some(path) = &config.signing_key_path {
            let der =
                Zeroizing::new(fs::read(path).map_err(|_| {
                    AetherError::ValidationFailed("cannot read signing key".into())
                })?);
            // OpenSSL emits PKCS#8 v1 without a redundant public key. Verify
            // the derived public key against the configured trust set.
            let pair = Ed25519KeyPair::from_pkcs8_maybe_unchecked(&der)
                .map_err(|_| AetherError::ValidationFailed("invalid Ed25519 PKCS#8 key".into()))?;
            if !trusted
                .values()
                .any(|public| public == pair.public_key().as_ref())
            {
                return Err(AetherError::ValidationFailed(
                    "untrusted signing key".into(),
                ));
            }
            Some(pair)
        } else {
            None
        };
        Ok(Self {
            group,
            signer,
            trusted,
        })
    }

    fn public(&self, wave: &Wave) -> Result<&[u8; 32]> {
        wave.source()
            .and_then(|name| self.trusted.get(name))
            .ok_or_else(|| AetherError::AuthorizationFailed("untrusted publisher".into()))
    }

    pub fn authorize(&self, wave: &Wave) -> Result<&Ed25519KeyPair> {
        let public = self.public(wave)?;
        self.signer
            .as_ref()
            .filter(|key| key.public_key().as_ref() == public)
            .ok_or_else(|| AetherError::AuthorizationFailed("no signing key for publisher".into()))
    }

    pub fn encode(&self, wave: &Wave) -> Result<Vec<u8>> {
        let signer = self.authorize(wave)?;
        let wave =
            serde_json::value::to_raw_value(wave).map_err(|_| AetherError::ProtectionFailed)?;
        let signature = signer.sign(wave.get().as_bytes()).as_ref().to_vec();
        self.group
            .encode(SUBJECT.as_bytes(), &Signed { wave, signature })
    }

    pub fn decode(&self, packet: &[u8]) -> Result<Wave> {
        let signed: Signed = self.group.decode(SUBJECT.as_bytes(), packet)?;
        let bytes = signed.wave.get().as_bytes();
        let wave: Wave =
            serde_json::from_slice(bytes).map_err(|_| AetherError::ProtectionFailed)?;
        UnparsedPublicKey::new(&ED25519, self.public(&wave)?)
            .verify(bytes, &signed.signature)
            .map_err(|_| AetherError::ProtectionFailed)?;
        Ok(wave)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_membership_alone_cannot_authorize_a_wave() {
        let group = Arc::new(GroupKey(random().unwrap()));
        let signer = Ed25519KeyPair::from_seed_unchecked(random().unwrap().as_ref()).unwrap();
        let public: [u8; 32] = signer.public_key().as_ref().try_into().unwrap();
        let wire = Wire {
            group: Arc::clone(&group),
            signer: Some(signer),
            trusted: [("alice".into(), public)].into(),
        };
        let wave = Wave::builder("room").source("alice").amplitude(0.1).build();
        let packet = wire.encode(&wave).unwrap();
        assert_eq!(wire.decode(&packet).unwrap().id(), wave.id());
        let mut signed: Signed = group.decode(SUBJECT.as_bytes(), &packet).unwrap();
        signed.wave =
            serde_json::value::to_raw_value(&Wave::builder("room").source("alice").build())
                .unwrap();
        let modified = group.encode(SUBJECT.as_bytes(), &signed).unwrap();
        assert!(matches!(
            wire.decode(&modified),
            Err(AetherError::ProtectionFailed)
        ));
    }

    #[test]
    fn records_are_randomized_bound_to_context_and_authenticated() {
        let key = GroupKey(random().unwrap());
        let wave = Wave::new("private.channel", "private-body".into());
        let packet = key.encode(SUBJECT.as_bytes(), &wave).unwrap();
        assert_ne!(packet, key.encode(SUBJECT.as_bytes(), &wave).unwrap());
        for value in ["private.channel", "private-body"] {
            assert!(!packet.windows(value.len()).any(|s| s == value.as_bytes()));
        }
        let decode = |data: &[u8]| key.decode::<Wave>(SUBJECT.as_bytes(), data);
        assert_eq!(decode(&packet).unwrap().id(), wave.id());
        assert!(key.decode::<Wave>(b"log", &packet).is_err());
        assert!(GroupKey(random().unwrap())
            .decode::<Wave>(SUBJECT.as_bytes(), &packet)
            .is_err());
        for i in [0, 4, 38, packet.len() - 1] {
            let mut bad = packet.clone();
            bad[i] ^= 1;
            assert!(decode(&bad).is_err());
            assert!(decode(&packet[..i]).is_err());
        }
        assert!(decode(&serde_json::to_vec(&wave).unwrap()).is_err());
    }
}
