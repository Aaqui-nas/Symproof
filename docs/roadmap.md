# Development roadmap

This roadmap favors small, testable and understandable increments. Each step must be validated before building the next one on top of it.

## Phase 0 — Setup

- [x] Create the Git repository.
- [x] Initialize a Rust project with Cargo.
- [x] Add formatting, linting and tests.
- [x] Write a first minimal program that compiles.
- [x] Document tool versions.

## Phase 1 — Mathematical foundations

- [x] Define the exact rational type.
- [x] Implement normalization, addition, subtraction, multiplication and valid division.
- [x] Test invariants and edge cases.
- [x] Define the representation of a monomial.
- [x] Define the canonical representation of a polynomial.
- [x] Implement polynomial addition, subtraction and multiplication.

## Phase 2 — First transformation

- [x] Define an AST faithful to the source.
- [x] Implement exponentiation by a natural number.
- [x] Implement `expand`.
- [x] Add unit tests and reference cases.
- [x] Guarantee deterministic output.

## Phase 3 — Minimal language

- [x] Define a tiny grammar.
- [ ] Write a simple lexer and parser that produce the AST.
- [ ] Add tests for parsing and error messages.
- [ ] Connect the parser to the symbolic engine.

## Phase 4 — Lean verification

- [ ] Choose and pin a Lean version.
- [ ] Test the representation of rationals and polynomials in Lean.
- [ ] Generate an equality statement.
- [ ] Generate or obtain a proof.
- [ ] Verify the result with Lean.
- [ ] Inspect axiom dependencies and reject `sorryAx`.
- [ ] Explicitly test a false case, a timeout and a case with `sorry`.

## Phase 5 — MVP CLI

- [ ] Create a `symproof` command.
- [ ] Accept an expression or a source file.
- [ ] Display the symbolic result and the status.
- [ ] Display precisely the verified proposition and the reason for an `UNVERIFIED` status.

## Outside the MVP

Do not start factorization, general rational expressions, an advanced REPL, LSP or LLVM before the 0.1 criteria are met.

## Planned versions

- **0.1**: exact rationals, polynomials, `expand`, equality verified by Lean.
- **0.2**: factorization and related properties, distinguishing equality from complete factorization.
- **0.3**: first propositions and automation of elementary proofs.
- **0.4**: guided proofs and new algebraic structures.
- **0.5+**: reals, differentiation, scientific computing and other domains, depending on results and needs.

The roadmap is indicative: do not implement future versions before the MVP is reliable.
