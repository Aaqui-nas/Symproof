# 0008 — Use `BigInt` for rationals

- **Status**: accepted
- **Recorded on**: 2026-12-28

## Context

Rationals must be exact, and `expand` quickly produces large coefficients. For `(x/2 - y/3)^n`, the final coefficients first exceed `i64` at `n = 40` and `i128` at `n = 81`. Intermediate computations can overflow earlier.

## Options considered

- **`i64` or `i128` with checked operations**: simple, fast and dependency-free, but every operation can fail and valid computations would be rejected.
- **`BigInt` from `num-bigint`, with our own rational type**: no fixed-size overflow and the rational logic stays in the project, but it is slower on small numbers, adds a dependency and requires explicit ownership handling.
- **`BigRational` from `num-rational`**: ready to use, but the project would not implement the rational logic itself.

## Decision

- Numerators and denominators are both `BigInt`, from the `num-bigint` crate.
- The rational type, its normalization and the GCD are written within the project.
- The rational type sets no size limit.

## Rationale

Exactness holds without handling overflow errors in every layer. Writing the rational type also serves the project's learning goal.

## Consequences

- The code must guarantee that the denominator is strictly positive, because `BigInt` is signed.
- The existing `gcd` function must be adapted from `u64` to `BigInt`.
- `BigInt` is not `Copy`, so operations must use references or explicit clones.
- Limits on oversized computations remain an [open question](../open-questions.md).
- `num-bigint` is not part of the trusted base: Lean still verifies the equalities.
