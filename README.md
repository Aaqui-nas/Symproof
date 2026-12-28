# Symproof

Symproof is a mathematical computation language that combines symbolic computation with formal verification.

The core idea: the symbolic engine performs a transformation, then a Lean backend checks the claimed equality. The language should make these guarantees accessible without requiring users to write Lean themselves.

## Project status

Symproof is at the design and setup stage. The first version targets polynomials with rational coefficients and the `expand` operation.

## Principles

- The symbolic engine is written in Rust.
- Lean is the independent verifier of the equalities produced.
- A computed transformation is not automatically a proof.
- `VERIFIED` always means that a specific proposition was accepted by Lean.
- LLM-generated code is not part of the trusted base.
- The project must remain understandable and be built step by step by its author.

## Documentation

- [Specification](docs/spec/README.md)
- [Roadmap](docs/roadmap.md)
- [Decisions](docs/decisions/README.md)
- [Open questions](docs/open-questions.md)
- [Contributing](CONTRIBUTING.md)

## License

Symproof is available under the [MIT License](LICENSE).
