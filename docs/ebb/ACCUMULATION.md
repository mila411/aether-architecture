# The queue may have no first entry

[The original protocol](PROTOCOL.md) · [The material test](YIELD.md)

The affine solver removes a piece at each change. A finite drawing has already given the universe a last change. Find out whether this is an artefact.

On the unit circle let w be the largest power of two no larger than x in (0,1). Put `y=x/w−1`. Take a single piecewise linear function B on [0,1], zero at both ends, one at 1/4 and minus one at 3/4. At phase zero put u=0. Everywhere else put

```text
u(x) = w h(w) B(y) / 4.
```

Try `h(w) = w, 1, 1+w, 1−w`. Each gives one continuous function, with bounded slope except for the ambiguity of a derivative at a corner. There is no supplied list of arrivals. There is considerable structure in the initial condition.

The primitive over each dyadic interval returns to the same minimum. Characteristics at the endpoints should stay put by the action principle. This opens the possibility of solving each interior separately, with no walls in the evolution law. Each interior has an initial negative slope of −h. Test four predictions.

| h | Predicted set of first folds in the interiors |
| --- | --- |
| w | No last one |
| 1 | Countably many at a single date |
| 1+w | A finite accumulation date approached from below |
| 1−w | An infimum that is never a first fold |

Resolve progressively finer portions of the same field and set the remainder to rest. Check that the finite solver agrees with the independent full solution on the portions both resolve. Derive the lost energy. Give all the folds the same yield stress. Can the work of a material with a positive threshold be complete even when the queue of the laboratory could never have begun?

Try to break the construction. Small changes of velocity across the seams could dislodge the stationary endpoints. The recipe confers correlations on all scales. It does not demonstrate their spontaneous production from smooth noise.
