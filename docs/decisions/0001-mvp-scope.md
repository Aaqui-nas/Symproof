# 0001 — Limit the MVP to `expand` on rational polynomials

- **Status**: accepted
- **Recorded on**: 2026-12-28

## Decision

Symproof combines symbolic computation with formal verification, initially for students and users doing symbolic computation. Version 0.1 handles polynomials with rational coefficients, with `expand` as its first operation. `factor` is deferred to 0.2 and native compilation (LLVM) is outside the initial scope.

## Rationale

Bring together ease of computation and explicit guarantees in a limited, testable MVP. The audience and scope may broaden later.
