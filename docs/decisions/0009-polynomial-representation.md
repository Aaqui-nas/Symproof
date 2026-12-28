# 0009 — Represent polynomials as sorted maps of monomials

- **Status**: accepted
- **Recorded on**: 2026-12-28

## Context

A polynomial associates monomials with rational coefficients. It needs a unique representation, so that equal polynomials compare equal, and a deterministic display. For example, with the variables `(x, y)`, `3*x^2*y + 1/2*x + 5` is `[2, 1] → 3`, `[1, 0] → 1/2`, `[0, 0] → 5`.

## Options considered

**Container**

- **`HashMap`**: fast access, but terms have no predictable order.
- **Sorted `Vec`**: compact, but sorting and combining terms must be maintained by hand.
- **`BTreeMap`**: always sorted with one entry per monomial, but somewhat slower than a `HashMap`.

**Variables**

- **One sorted list shared by the whole computation**: simple operations, but all variables must be known beforehand.
- **One list per polynomial, realigned by each operation**: flexible, but more complex and error-prone.
- **Variable names inside each monomial**: no possible confusion, but heavier, with a hand-written term order.

**Term order**

- **Lexicographic**: `x + y^3`.
- **Total degree, then lexicographic**: `y^3 + x`.

## Decision

- A polynomial is a `BTreeMap` from monomials to `Rational` coefficients, without zero coefficients.
- All polynomials in a computation share one list of variables, sorted alphabetically. Each polynomial keeps this list, and an operation between different lists panics with a clear message.
- Terms are ordered by decreasing total degree, then lexicographically: `x^2`, `x*y`, `y^2`, `x`, `y`, `1`.
- Exponents are `u32`, and adding them is checked: an overflow never gives a wrong result silently.

## Rationale

`BTreeMap` guarantees grouping and order by construction. A shared variable list keeps operations simple, and ordering by degree matches usual mathematical writing.

## Consequences

- Every operation must remove zero coefficients, otherwise `x - x` would differ from `0`.
- Variables must be collected from the whole expression before computing.
- Different variable lists indicate an internal bug, never a user error.
- User-facing limits on exponents and oversized computations remain an [open question](../open-questions.md).
