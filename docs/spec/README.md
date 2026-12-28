# Symproof specification

## Vision

Symproof is a mathematical computation language that brings together symbolic computation and formal verification. Users express computations in a textual syntax close to mathematics. A symbolic engine written in Rust performs the transformations; Lean checks the claimed equalities.

The goal is not to replace Lean, nor to create a general-purpose proof assistant right away. It is to build an accessible mathematical interface whose results can come with formal guarantees.

## Core principles

1. **Computation and proof are distinct.** The engine can compute a result that has not been verified yet.
2. **Lean is the independent verifier.** The Rust engine is not part of the trusted base.
3. **A guarantee applies to a specific statement.** `VERIFIED` must always say what was verified.
4. **Validity conditions are preserved.** A transformation must not silently lose its assumptions.
5. **The scope grows gradually.** The MVP does not try to cover all of mathematics.
6. **The syntax must be easy to type.** It draws on mathematical notation without requiring LaTeX or hard-to-type Unicode characters.

## Contents

| Document | Topic |
|---|---|
| [mvp-scope.md](mvp-scope.md) | What version 0.1 does, what it excludes, and its acceptance criteria |
| [syntax.md](syntax.md) | Grammar, names and rejected inputs |
| [semantics.md](semantics.md) | Mathematical rules: rationals, division, powers |
| [architecture.md](architecture.md) | Processing pipeline and data model |
| [verification.md](verification.md) | Statuses, Lean verification and trust conditions |
