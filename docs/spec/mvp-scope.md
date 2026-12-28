# MVP scope

## MVP 0.1 scope

MVP 0.1 supports:
- symbolic variables;
- integers;
- exact rationals;
- polynomials in one or more variables;
- addition, subtraction and multiplication;
- powers with natural number exponents;
- division by a nonzero rational constant, interpreted as multiplication by its inverse;
- the `expand` operation;
- generation of a Lean equality statement and verification of that statement.

Target examples:

```text
expand((x + 1)^2)
expand((x/2 - y/3)^2)
expand((x + 2*y - 3*z)^3)
```

The output may distinguish the computed result from its verification status, for example:

```text
x^2 + 2*x + 1
[equality proved by Lean]
```

### Out of scope for 0.1

- factorization (`factor`, planned for 0.2);
- symbolic division by a polynomial;
- general rational expressions;
- floating-point numbers and approximate numerical computation;
- differentiation and integration;
- general theorem proving;
- interactive proof tactics;
- LLVM and native compilation.

## MVP 0.1 acceptance criteria

- Rationals are exact and canonical.
- Polynomial operations pass unit tests.
- `expand` produces a deterministic canonical form.
- Tests cover multivariate polynomials and rational coefficients.
- A correct equality can be verified by Lean.
- A deliberately incorrect equality is not marked `VERIFIED`.
- A proof relying on `sorryAx` is never marked `VERIFIED`.
- Errors before a proposition exists, including exceeded computation limits, are reported clearly without a verification status.
- Verification errors, limits and timeouts produce `UNVERIFIED` with an explicit reason.
- Users can run a first command from a CLI.
