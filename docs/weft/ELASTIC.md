# A return without a returning world

[Guide](README.md) · [Compare two preparations](index.html#twins) · [Elastic field](../../research/aether-weft/src/elastic.rs) · [Transparent string](../../research/aether-weft/src/string.rs)

The [grain-size control](MOTION.md) makes a continuum limit of the counting effect doubtful. These are two other media. They give up the discrete collision rule and restore a spatial coordinate and continuous time. They ask which observational difficulties depend on integer remnants.

## Two preparations of one elastic material

On a ring of circumference 2π let s = (u,v,w) contain a common displacement and two internal ones. Define light to be the common velocity. Set b = 3/(2√2) and use

```text
sₜₜ = G sₓₓ − K s                   light = uₜ

    [ 5/2   b     b  ]
G = [  b   3/2    0  ]             K = diag(0, 1, 3/4)
    [  b    0    7/4 ]

e = (sₜ·sₜ + sₓ·G sₓ + s·K s)/2      j = −sₜ·G sₓ
```

The leading minors of G are 5/2, 21/8 and 93/32. The energy is nonnegative. Differentiating gives ∂ₜe + ∂ₓj = 0. Both internal fields couple to the common one through strain. Reflection of x and reversal of time are symmetries.

Start at zero displacement. For one preparation add a uniform velocity to v and for the other to w.

```text
sₜ(x,0) = (0, cos x/√2, cos x/√2) + (0,1,0)  or
          (0, cos x/√2, cos x/√2) + (0,0,1)
```

Every point has the same energy in both preparations. Light and energy current vanish initially. The spatial mean energy is 3/4. For the unit harmonic, G+K restricted to u and (v+w)/√2 has diagonal entries 5/2 and off-diagonal entries 3/2. The eigenvalues are 4 and 1. The uniform motion has no strain. Thus, for **all** positions and times in either preparation,

```text
uₜ(x,t) = cos x (cos 2t − cos t)/2 .
```

At π the whole unit harmonic is in the common velocity. At 2π it has returned to the hidden motion. The first uniform oscillator has also returned. The second has angular frequency √3/2. A full return must be a multiple of 2π from the unit harmonic and cannot also complete a positive integer number of these irrationally related cycles. The second medium never returns exactly. This says nothing against close approaches.

The [sampled fields](twins.csv) include light, local energy, current and the initially loaded internal velocity at x = site × π/4 and t = eighths_pi × π/8. At x = 0 and t = 2π the energies differ by (1 − cos(√3π))/√2, about 0.23608. A local calorimeter can tell. The equality of the light follows from the modes, independently of the rounding in a file.

## A controlled leak

Change the extra velocity from 1 to 1 + ε cos(2x), keeping pointwise initial energy equal between preparations. The second harmonic uses H = 4G+K. Its contribution to the velocity evolves by the matrix series I − Ht²/2 + H²t⁴/24 + …. The u couplings to v and w still match in H. In H² they differ by −3b. Hence

```text
light₁ − light₂ = −b ε t⁴ cos(2x)/8 + O(ε t⁶).
```

[At x = 0](perturb.csv) the scaled reading for ε = 1/4 and t = 1/32 is −0.132476, close to −b/8 ≈ −0.132583. The code sums 24 updates of the series for t ≤ 1. The [tests](../../research/aether-weft/tests/elastic.rs) check the unperturbed modes independently, the leading difference and local energy balance including the cross terms. A quiet direction in the space of preparations need not stay quiet when given structure.

## How long could a periodic world imitate fresh arrivals?

In a separate transparent string let uₜₜ = uₓₓ on a ring of length N = 2m+1. Initially uₜ = 0. In each unit cell i prepare a sign σᵢ multiplying a smooth-ended strain bump. With r measured from the centre,

```text
f(i+r) = σᵢ (cos(2πr) + cos(4πr))/2,     |r| ≤ 1/2 .
```

Both f and its derivative match at cell boundaries. Each cell has zero net extension and energy 1/8. The initial current vanishes. The two travelling characteristics give uₜ(0,t) = [f(t) − f(−t)]/2. Every preparation is fixed at birth and repeats after N units of time.

At integer visits 1 through m, every reading uses a new pair of cells. Count all 2ᴺ preparations equally. The readings are independent with probabilities 1/4, 1/2, 1/4 at −1, 0, +1. A comparison source drawing new independent signs on every visit has **exactly the same law for the entire prefix**. There is no distinguishing test on this record, even with unlimited computation. The cell signs, observation position and cadence are essential to that statement.

Then the same pairs arrive in reverse order with opposite sign. A fresh pair matches the required opposite reading with average probability (1/4)² + (1/2)² + (1/4)² = 3/8. For magnitudes the probability is 1/2. The first d mirrored pairs are disjoint, so the probabilities multiply. At visit N the forced zero contributes one further factor of 1/2. On every supported word the fresh probability is at most the closed probability. Thus best accuracy at equal priors is one minus half the matching probability. It rises from 50% at m to 81.25% at m+1 for signed light.

[Exact overlap through the first lap](echoes.csv) · [Enumeration through m = 7](echo_counts.csv) · [String tests](../../research/aether-weft/tests/string.rs)

One can purchase any prescribed finite interval of local indistinguishability in this mathematical family by increasing the prepared length, initial order and energy. The executable count formula covers m ≤ 40. The string preserves travelling characteristics, a substantial concession compared with Weft. The elastic twins, in turn, are two deterministic worlds. Their counterexample concerns exact return of the entire state. Neither experiment decides whether nature supplies chance.
