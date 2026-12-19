# Records of emitters, reflectors and two readers

[Research note](../notes/EXCHANGE.md) · [Recheck archived readings](../notes/EXCHANGE.md#replay) · [Field calculation](../../research/aether-optics/examples/ether_exchange.rs) · [Individual reader](../../research/aether-optics/examples/exchange_read.rs)

All CSVs use dimensionless units and one header row excluded from counts. Within each folder corresponding rows refer to the same field. Keep row numbers out of the observer’s input.

- `a.csv` and `b.csv` are personal notebooks. `s1` to `s64` give local tilt when the observer’s hand advances $j/32$ turns after its own action. Keep zeros and signs.
- `reply_a.csv` and `reply_b.csv` hold the symbol `sent` **sent by that observer** and a second notebook beginning there. They exclude the peer’s symbol.
- `lab.csv` is the laboratory ledger opened afterwards. No observer gets `a.csv` joined to `b.csv` or a notebook joined to the ledger. `again` takes a single person’s first record, own sent symbol and second record in order. Later columns also return [an estimate](../notes/EXCHANGE.md#estimate) allowing angle changes in the second round.

## First reception

| Trial | Rows | Conditions |
|---|---:|---|
| [series](series/lab.csv) | 226 | 193², six variations with 16 settings each |
| [repeat](repeat/lab.csv) | 66 | 241², angle and combined variation, eight settings each |
| [left](left/lab.csv) | 98 | A emits alone, 16 settings each |
| [right](right/lab.csv) | 98 | B emits alone, 16 settings each |
| [faded](faded/lab.csv) | 98 | History differs only in in-plane motion outside both observers, 16 settings each |
| [controls](controls/lab.csv) | 155 | Controls below concatenated in order, no calibration examples |

The first 34 rows in each of the first five groups are calibration, 17 without and 17 with a past exposure. Within each group `index` 0 is standard. Then vary A and B angles, radii, times and centres individually in small and large steps. In subsequent tests `index` indexes the [settings](../../research/aether-optics/examples/ether_exchange/trials.rs). See [section 7](../notes/EXCHANGE.md#judge) for magnitudes.

In `controls`, `trial` follows `audit cuts near fine-cuts coarse fine finer time wide free cube cube-fine drift`. Under `audit`, `a_only` and `b_only` light one side, `silent` leaves both inactive, `centred` removes offset and `reversed` reflects both offsets. In `cuts near fine-cuts`, `index=1` disconnects the initial coupling. `live` keeps that coupling while `plane strip outside` restore the standard coupling at time 12. Ledger `g` is the value after replacement. In `drift`, cases beginning `seed_` vary initial inhomogeneity height during formation. `strength` varies peak angle of earlier exposure.

| Ledger columns | Quantities |
|---|---|
| `case index` | Intervention and setting number |
| `dim n width ticks b g` | Dimension, sites per side, domain length, steps per unit time, internal spring speed and optical coupling |
| `distance old imbalance` | Distance of distant emitter from origin, peak angle on the negative side and relative deviation in magnitude on the other side |
| `a_turn a_width a_alarm a_skew` | A’s peak angle, radius, turns to emission and centre shift. Likewise for `b_`. |
| `dark pre_tip` | Maximum magnitudes of $w,\dot w,z,p_z$ on the cancellation plane before the first later emission and of $z$ at both markers |
| `old_light_t1 old_light_open` | Optical energy at time 1 and just before first emission |
| `open_a open_b spin_min max_move` | Steps reaching scheduled emission for each person, minimum rotation density along each marker and maximum displacement from the initial position |
| `work spin_cost` | Sum of absolute total energy changes across emission operations and total spin removed by them |
| `energy_error spin_error edit_energy` | Final relative energy change, relative rotation change excluding interventions and energy change from state replacement. Adjust reference energy and rotation for replacement. |

For `outside` and `faded` compute the ledger on a no-history copy receiving external changes. `old` denotes assigned history. For previous light levels or distant emission cost refer to `live`.

## Send answers by light

| Trial | Rows | `again` argument | Initial calibration rows | Remainder |
|---|---:|---:|---:|---|
| [talk](talk/lab.csv) | 136 | 8 | 68 | 64 unknowns and four `detached` cases |
| [talk-fine](talk-fine/lab.csv) | 68 | 4 | 36 | 32 unknowns |
| [talk-wide](talk-wide/lab.csv) | 36 | 2 | 20 | 16 unknowns |
| [talk-again-small](talk-again-small/lab.csv) | 232 | 17 | 136 | 64 unknowns and 32 one-sided retests |
| [talk-again-faded](talk-again-faded/lab.csv) | 232 | 17 | 136 | 64 unknowns and 32 one-sided retests with history differing only in motion outside both readers |

For the first three groups `hear` alone calibrates on the first four `code` rows. `again` also uses `code_gain code_loose`. For each past and setting force AB symbols in order 00, 01, 10 and 11. `detached` tests symbols with optical coupling off. Exclude `a_score b_score` there from history accuracy as outside calibration.

The last two groups use `again 17` ordering. Append `talk-verify` to `talk-again-small` and `talk-verify-faded` to `talk-again-faded` without headers. Retests `change_a` and `change_b` add or subtract 0.02 from the indicated side’s second angle multiplier only. Add for settings 64 and 65, subtract for 66 and 67 and repeat this order twice. Initial `repeat_cal` forces four symbol pairs per past in the same order with 17 settings per pair. `new_gain new_loose` changes second-round actuation conditions. Where calibration and unknown samples originally interleaved, calibration was moved to the front for notebook input. Current code emits this order directly.

Ledger `kind` gives series name, `a_sent b_sent` actual symbols sent, `a_score b_score a_error b_error` first scores and residuals. `a_open a_done a_reply` give steps of first emission, first notebook completion and reply, with equivalents for B. `min_spin` is the minimum rotation density through completion of the second notebook.

## Direct field checks

| Test | Measurement |
|---|---|
| [growth](growth.csv) | Formation mean, rotation density at four places and optical energy |
| [birth](birth.csv) | Total and kinetic optical energy after initial `pz`, peak absolute optical velocity near each centre and cumulative net outward transfer across enclosing edges. `free` has no intervention after time 0. |
| [echo](echo.csv) and [band](band.csv) | Detection times of changes in outgoing wave, peer tilt, return and source tilt. Blanks mean no detection. `gap_q` gives peak internal amplitude on the test line and two neighbouring columns. For `toward away returned` see [section 4](../notes/EXCHANGE.md#mirror). |
| [scatter](scatter.csv) | Auxiliary waves originating near B. `seed` marks initial inhomogeneity at B, `on` emission at A and `rebuild_error` error after summing partitioned optical displacement and velocity. |
| [reverse](reverse.csv) | Maximum absolute error relative to the forward run with different velocities reversed. `light_peak` gives peak magnitude of $w$ at forward time 6. `residual_light` is the final maximum magnitude of $w,\dot w$, `axial_error` gives error in $p_z$ and `internal_error` gives errors across internal displacements and velocities. |
| [late](late.csv) | RMS differences `first second` of records in two worlds with identical actions. `dark lit` give second tilt RMS in each world. |

## Extract notebooks from computation

Set up `out`, `ex` and `read` using [the reproduction procedure](../notes/EXCHANGE.md#replay). The example uses a small sample without rerunning every output.

```sh
"$out/ex" both talk-check > "$out/full.csv"
awk -F, -v dest="$out" '
function block(first, last, path, prefix, j, line) {
  line=prefix
  for (j=first;j<=last;j++) {
    line=line (j==first ? "" : ",") (NR==1 ? "s" (j-first+1) : $j)
  }
  print line > (dest "/" path)
}
NF != 278 { exit 1 }
{
  block(1,64,"a.csv","")
  block(65,128,"b.csv","")
  block(129,192,"reply_a.csv",NR==1 ? "sent," : $262 ",")
  block(193,256,"reply_b.csv",NR==1 ? "sent," : $263 ",")
}' "$out/full.csv"
cut -d, -f257- "$out/full.csv" > "$out/lab.csv"
"$out/read" hear < "$out/reply_a.csv"
paste -d, "$out/b.csv" "$out/reply_b.csv" | "$out/read" again 2
```

For first-round-only series the first and next 64 columns of `both` are notebooks. Rename headers `s1` to `s64`. Columns from 129 onwards form the ledger. Pass one of `a b lab` first for a single table. For `controls` the ledger adds the original test name in the final column. Direct field checks take `both` followed by the filename stem.

`check book-check birth-check echo-check band-check scatter-check late-check talk-check` are small tests. `talk-again` and `talk-again-fine` extend their grids to 193² and 241². Those measurements are absent from this archive.
