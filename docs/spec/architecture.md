# Architecture

## Conceptual architecture

```text
Source
  -> Lexer / Parser
  -> AST faithful to the syntax
  -> Semantic analysis
  -> Internal polynomial representation
  -> Rust symbolic engine
  -> Result expression
  -> Generation of a Lean statement and proof
  -> Lean verification
  -> Result + status + verified proposition
```

The AST preserves the structure of the user's text. The internal mathematical representation is canonical and optimized for computation. These two representations must not be confused.

The left-hand side of the Lean statement comes from the AST, never from the internal polynomial.

## Proposed data model

### Expression

An expression is a tree of numbers, variables and operations, without `expand`, which is a command. See [decision 0010](../decisions/0010-expression-tree.md).

### Rational

A rational is stored as two `BigInt` values, with:
- a strictly positive denominator;
- a numerator and denominator whose GCD is 1;
- zero normalized to `0/1`.

`BigInt` has no fixed size, so rational operations do not overflow. See [decision 0008](../decisions/0008-bigint-rationals.md).

### Monomial

A multivariate monomial is represented by a vector of `u32` exponents. Exponents follow the alphabetical order of the variables, which is shared by the whole computation. Adding exponents is checked for overflow.

### Polynomial

A polynomial is a canonical collection of monomials associated with rational coefficients:
- zero coefficients are removed;
- identical monomials are combined;
- terms are displayed by decreasing total degree, then in lexicographic order.

The collection is a `BTreeMap`. See [decision 0009](../decisions/0009-polynomial-representation.md).
