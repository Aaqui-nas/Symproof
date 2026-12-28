# 0011 — Limit the size of computations

- **Status**: accepted
- **Recorded on**: 2026-12-28
- **Amended on**: 2026-12-28, to add the total degree limit

## Context

A short expression such as `(x+y+z)^1000000` can require a huge computation. Measurements with the current engine, in release mode:

| Computation | Terms | Time |
|---|---|---|
| `(x+1)^1000` | 1,001 | 0.3 s |
| `(x+y+z)^100` | 5,151 | 0.15 s |
| `(x+y+z)^140` | 10,011 | 0.4 s |

## Options considered

- **No limit**: simple, but a short input can exhaust memory.
- **Exponent limit only**: does not stop nested powers.
- **Limits on exponents, total degree, terms and number size**: covers the known extreme cases.

## Decision

A computation returns a clear error when it exceeds one of these limits:

- 1,000 for an exponent written in a `Power` node, checked before computing;
- 1,000 for the total degree of a polynomial;
- 10,000 terms in a polynomial;
- 100,000 bits in the numerator or denominator of a coefficient.

## Rationale

These limits accept computations well beyond common use. The limit on number size is needed because `((2^1000)^1000)^1000` has a single term but would exhaust memory. The exponent limit stops long computations with small results, such as `1^4000000000`. The degree limit stops nested powers such as `(((x^1000)^1000)^1000)^1000` before their exponents overflow.

## Consequences

- The limits do not guarantee a maximum running time.
- `x^1000 * x` is rejected, because its total degree is 1,001.
- Exceeding a limit is an error, never a wrong or truncated result.
- They will be reviewed in phase 4, because Lean may need lower ones.
