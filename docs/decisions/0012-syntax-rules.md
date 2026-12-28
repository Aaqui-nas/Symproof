# 0012 — Define the syntax rules and error results

- **Status**: accepted
- **Recorded on**: 2026-12-29

## Context

Each input must have a single meaning. If the parser reads something other than what the user meant, Lean can prove a correct equality about the wrong expression.

## Options considered

- **`-x^2`**: `-(x^2)`, the mathematical convention, or `(-x)^2`, as in Excel.
- **Implicit multiplication**: none, only a number followed by a letter (`2x`), or everywhere (`xy`).
- **`x^2^3`**: an error, `x^(2^3)`, or `(x^2)^3`.
- **Errors before any proposition exists**: a separate error without a status, or `UNVERIFIED` with a reason.

## Decision

- `-x^2` means `-(x^2)`.
- Multiplication is always written `*`.
- `x^2^3` is an error. An exponent is a natural number written directly.
- A name is an ASCII letter followed by letters, digits or `_`. `expand` is reserved.
- An input is exactly one `expand(...)` command.
- Operators of equal precedence are read from left to right.
- Decimals are rejected.
- Expression depth is limited. The value will be measured and recorded when the parser is written.
- Syntax errors, `expand` errors and exceeded computation limits return an error without a verification status. `UNVERIFIED` is reserved for a stated proposition that was not proved, for example after a Lean timeout.

The full grammar is in [syntax.md](../spec/syntax.md).

## Rationale

With `2x` accepted, `1/2x` could mean `(1/2)*x` or `1/(2*x)`. With `xy` read as a product, names such as `alpha` would be impossible. The usual reading of `x^2^3` is `x^(2^3)`, but the AST only stores an integer exponent, so asking for parentheses avoids a surprise.

A status describes a proposition. For `(x + `, there is nothing to verify.

## Consequences

- `2x` needs a helpful error message that suggests `2*x`.
- Implicit multiplication after a number can be added later without changing the meaning of valid inputs.
- The depth limit must cover both nested parentheses and long chains such as `1+1+1+...`, because both produce deep trees that recursive functions must traverse.
- The MVP acceptance criterion on errors is updated.
