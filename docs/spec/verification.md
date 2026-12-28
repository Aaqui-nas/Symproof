# Verification

## Result kind and verification status

These two dimensions are independent.

### Kind (MVP)

- `Symbolic`: symbolic expression produced by the engine.
- `Proposition`: mathematical statement submitted to the verifier.

Numerical approximations may be added later.

### Status

| Status | Meaning |
|---|---|
| `VERIFIED` | Lean accepted the proof of the explicitly stated proposition. |
| `REFUTED` | An exact and valid counterexample was found. |
| `UNVERIFIED` | No valid proof was obtained; a reason must be provided. |

Example reasons for `UNVERIFIED`: timeout, recursion limit, translation error, Lean error, tactic unable to conclude.

A failed proof or a timeout is not a refutation.

A status always applies to a stated proposition. Syntax errors, `expand` errors and exceeded computation limits occur before one exists, so they are reported as errors without a status. See [decision 0012](../decisions/0012-syntax-rules.md).

**Important:** in 0.1, the verifier establishes equality between the source expression and the produced expression. This does not automatically prove a stronger property of the operation. For example, a verified equality is not enough to claim that a factorization is complete or that the factors are irreducible.

## Lean verification

For 0.1, start with the simplest mechanism: generate a Lean proposition expressing equality between the source expression and the expanded result, then have Lean check a proof.

Do not prematurely introduce a proprietary certificate format or a Proof IR if Lean equality is enough for the prototype.

Trust conditions:
- the proof must be accepted by the Lean verifier;
- the program must inspect the theorem's axiom dependencies;
- any dependency on `sorryAx` must prevent the result from being marked `VERIFIED`;
- other allowed axioms must be explicitly defined;
- do not rely solely on the Lean process's exit code;
- eventually, avoid depending on fragile parsing of human-readable text to inspect axioms.

The Lean version, any Mathlib dependency and the tactics actually available must be tested and documented. Do not assume that `grind` or `ring` are available in a minimal Lean installation.
