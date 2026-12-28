# Semantics

## Initial mathematical semantics

- Rationals are exact and never stored as floating-point numbers.
- A rational is canonical: integer numerator, strictly positive denominator, reduced fraction; zero is represented as `0/1`.
- The denominator of a rational can never be zero.
- Division by a nonzero rational constant is allowed. The divisor may be any expression without variables, such as `3-1`.
- Division by zero is forbidden.
- Exponents are natural numbers.
- In the polynomial algebra, `p^0 = 1`, including when `p` is the zero polynomial.
- Symbolic division by a polynomial is not supported in 0.1.
- Computations beyond the [size limits](../decisions/0011-computation-limits.md) return an error.
