# Open questions

Nothing listed here has been decided. Once settled, a question becomes a record in [decisions/](decisions/README.md) and is removed from this list.

## Before phase 3 — Language

- What is the precedence of unary minus in `-x^2`, and should implicit multiplication (`2x`) be accepted?
- What status should be given to errors with no proposition to verify, such as a syntax error or an exceeded computation limit?

## Before phase 4 — Lean

- Which Lean version and dependencies should be pinned, Mathlib in particular?
- Which reliable interface should be used to inspect theorem axioms?
- How should the Lean process be isolated and limited?
- How can we ensure that the Lean statement faithfully translates the source AST? The architecture diagram does not show this link, and it makes both the parser and the Lean generator critical components.
- How should division be translated, given that Lean defines `x / 0 = 0` in ℚ and that `1 / 2` is `0` in the natural numbers?
- Is `REFUTED` part of 0.1? No roadmap step searches for counterexamples.
