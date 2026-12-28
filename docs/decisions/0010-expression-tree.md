# 0010 — Represent source expressions with a mathematical AST

- **Status**: accepted
- **Recorded on**: 2026-12-28

## Context

A canonical polynomial does not remember what the user wrote: `(x + 1)^2` and `x^2 + 2*x + 1` are the same value. Lean must compare the source expression with the result, so the source needs its own representation.

## Options considered

- **When**: in phase 2, so that `expand` starts from the real expression, or in phase 3 with the parser, which would require rewriting `expand`.
- **Unary minus**: a dedicated node, or `0 - x`, which is not faithful to the source.
- **`expand`**: a node of the tree, or a command applied to a tree.
- **Divisors**: numbers only, any expression without variables, or any polynomial.

## Decision

- The AST is introduced in phase 2. Tests build it by hand until the parser exists.
- Its nodes are:
  - `Number`: a non-negative integer;
  - `Variable`: a name;
  - `Negate`: one expression;
  - `Add`, `Subtract`, `Multiply`, `Divide`: two expressions;
  - `Power`: one expression and a `u32` exponent.
- `expand` is a command applied to a tree, not a node.
- In 0.1, a divisor must contain no variables and must not be zero. `x/2` and `x/(3-1)` are accepted; `x/0` and `x/y` are distinct errors.

## Rationale

The tree stays purely mathematical and faithful to the source, so it can be both expanded and translated to Lean. Dividing by an expression with variables is excluded because the result is generally not a polynomial, and simplifying it requires conditions such as `x ≠ 0`.

## Consequences

- The AST can represent `x/0` and `x/y`; the conversion to a polynomial rejects them.
- `(x + 1)^y` cannot be represented.
- Supporting more divisors later will not require a new node, but will require a result type beyond polynomials.
- `1/2` is a `Divide` node, not a number.
