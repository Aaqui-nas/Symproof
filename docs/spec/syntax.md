# Syntax

The reasons behind these rules are in [decision 0012](../decisions/0012-syntax-rules.md).

## Grammar

`{ }` means zero or more times, `[ ]` means optional.

```text
command    = "expand" "(" expression ")"
expression = term { ("+" | "-") term }
term       = unary { ("*" | "/") unary }
unary      = "-" unary | power
power      = atom [ "^" number ]
atom       = number | name | "(" expression ")"

number     = digit { digit }
name       = letter { letter | digit | "_" }
```

- Letters are the ASCII letters `a` to `z` and `A` to `Z`; digits are `0` to `9`.
- Names are case-sensitive. `expand` is reserved and cannot name a variable.
- Whitespace between tokens is ignored.
- An input contains exactly one command.

## Reading examples

| Input | Meaning |
|---|---|
| `-x^2` | `-(x^2)` |
| `2*-x` | `2*(-x)` |
| `a - b - c` | `(a - b) - c` |
| `1/2*x` | `(1/2)*x` |
| `x2`, `xy` | one variable each |

These expressions are written inside `expand(...)`.

## Rejected inputs

| Input | Reason |
|---|---|
| `expand(2x)` | multiplication must be written `2*x` |
| `expand(x^2^3)` | parentheses are required: `(x^2)^3` |
| `expand(x^(2))`, `expand(x^-1)` | an exponent is a natural number written directly |
| `expand(0.5)` | decimals are not supported: write `1/2` |
| `x + 1`, `expand(x) + 1` | the input must be a single `expand(...)` command |
| `expand((x + )` | incomplete expression |

A syntax error gives its position in the input. It has no verification status: see [verification.md](verification.md).
