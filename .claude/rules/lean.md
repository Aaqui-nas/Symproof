---
paths:
  - "**/*.lean"
  - "**/lean-toolchain"
  - "src/**/*lean*"
  - "src/**/*lean*/**"
  - "docs/spec/verification.md"
---

# Rules for the Lean part

- Check the Lean version and the availability of `Rat`, `grind` and `ring` in the chosen environment. Do not assume they are present without an extra dependency.
- Lean must verify the statement independently of the Rust engine. The left-hand side must match the expression written by the user, not the already expanded polynomial.
- Do not rely on Lean's exit code alone: also check the axioms the theorem depends on.
- Any test proposal must include a false case, a timeout and a case with `sorry`.
