# 0004 — Verify equalities with Lean

- **Status**: accepted
- **Recorded on**: 2026-12-28

## Decision

Lean verifies the equalities produced. The trusted base is the Lean verifier and the chosen trusted kernel; the Rust engine and LLM-generated code are not part of it.

## Rationale

Obtain verification that is independent of the computation engine.
