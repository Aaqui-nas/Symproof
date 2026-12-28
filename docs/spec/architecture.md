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

## Proposed data model

### Rational

A rational is stored as two signed/unsigned integers suited to the implementation, with:
- a strictly positive denominator;
- a numerator and denominator whose GCD is 1;
- zero normalized to `0/1`.

The concrete integer types and overflow handling must be decided before implementation. Do not ignore overflows.

### Monomial

A multivariate monomial is represented by a vector of natural number exponents associated with a stable variable order.

### Polynomial

A polynomial is a canonical collection of monomials associated with rational coefficients:
- zero coefficients are removed;
- identical monomials are combined;
- storage and display order is deterministic.

The exact structure may be adjusted after comparing the options (for example, `BTreeMap` or a sorted vector representation).
