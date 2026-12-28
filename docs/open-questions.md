# Open questions

Nothing listed here has been decided. Once settled, a question becomes a record in [decisions/](decisions/README.md) and is removed from this list.

## Before phase 1 — Rationals and polynomials

- Which integer types should be used for numerators and denominators? What is the overflow strategy?
- Which Rust data structure should represent polynomials?
- Which monomial order should be used for display and serialization?

## Before phase 2 — `expand`

- Should a minimal AST be defined in phase 2? Multiplying canonical polynomials already amounts to expanding.
- What limits should apply to oversized computations, such as `(x+y+z)^1000000`?

## Before phase 3 — Language

- How should unary minus (`-x^2`), implicit multiplication (`2x`) and compound constant divisors (`x/(3-1)`) be handled?
- What status should be given to errors with no proposition to verify, such as a syntax error?

## Before phase 4 — Lean

- Which Lean version and dependencies should be pinned, Mathlib in particular?
- Which reliable interface should be used to inspect theorem axioms?
- How should the Lean process be isolated and limited?
- How can we ensure that the Lean statement faithfully translates the source AST? The architecture diagram does not show this link, and it makes both the parser and the Lean generator critical components.
- How should division be translated, given that Lean defines `x / 0 = 0` in ℚ and that `1 / 2` is `0` in the natural numbers?
- Is `REFUTED` part of 0.1? No roadmap step searches for counterexamples.
