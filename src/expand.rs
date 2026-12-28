use crate::expression::Expression;
use crate::polynomial::Polynomial;
use crate::rational::Rational;

use num_bigint::BigInt;

#[derive(Debug, PartialEq, Eq)]
pub enum ExpandError {
    DivisionByZero,
    VariableDivisor,

    TooManyTerms,
    DegreeLimitExceeded,
    CoefficientTooLarge,
    ExponentTooLarge,
}

const MAX_TERMS: usize = 10_000;
const MAX_DEGREE: u32 = 1_000;
const MAX_COEFFICIENT_BITS: u64 = 100_000;

pub fn expand(expr: &Expression) -> Result<Polynomial, ExpandError> {
    let variables = expr.variables();

    let result = expand_inner(expr, &variables)?;

    check_limits(&result)?;

    Ok(result)
}

fn expand_inner(expr: &Expression, variables: &[String]) -> Result<Polynomial, ExpandError> {
    match expr {
        Expression::Number(value) => {
            let rational = Rational::new(value.clone(), BigInt::from(1)).unwrap();

            let result = Polynomial::constant(variables.to_vec(), rational);

            check_limits(&result)?;

            Ok(result)
        }

        Expression::Variable(name) => {
            let index = variables
                .iter()
                .position(|v| v == name)
                .expect("variable must exist in the variable list");

            let result = Polynomial::variable(variables.to_vec(), index);

            check_limits(&result)?;

            Ok(result)
        }

        Expression::Negate(expr) => {
            let polynomial = expand_inner(expr, variables)?;

            let zero = Polynomial::constant(variables.to_vec(), rational(0, 1));

            let result = &zero - &polynomial;

            check_limits(&result)?;

            Ok(result)
        }

        Expression::Add(lhs, rhs) => {
            let lhs = expand_inner(lhs, variables)?;
            let rhs = expand_inner(rhs, variables)?;

            let result = &lhs + &rhs;

            check_limits(&result)?;

            Ok(result)
        }

        Expression::Subtract(lhs, rhs) => {
            let lhs = expand_inner(lhs, variables)?;
            let rhs = expand_inner(rhs, variables)?;

            let result = &lhs - &rhs;

            check_limits(&result)?;

            Ok(result)
        }

        Expression::Multiply(lhs, rhs) => {
            let lhs = expand_inner(lhs, variables)?;
            let rhs = expand_inner(rhs, variables)?;

            let result = lhs
                .multiply_with_limit(&rhs, MAX_TERMS)
                .ok_or(ExpandError::TooManyTerms)?;

            check_limits(&result)?;

            Ok(result)
        }

        Expression::Divide(lhs, rhs) => {
            if !rhs.variables().is_empty() {
                return Err(ExpandError::VariableDivisor);
            }

            let numerator = expand_inner(lhs, variables)?;
            let denominator = expand_inner(rhs, variables)?;

            check_limits(&denominator)?;

            let value = denominator
                .constant_value()
                .expect("a variable-free polynomial must be constant");

            if value.is_zero() {
                return Err(ExpandError::DivisionByZero);
            }

            let one = rational(1, 1);

            let inverse = (&one / &value).map_err(|_| ExpandError::DivisionByZero)?;

            let inverse_polynomial = Polynomial::constant(variables.to_vec(), inverse);

            let result = numerator
                .multiply_with_limit(&inverse_polynomial, MAX_TERMS)
                .ok_or(ExpandError::TooManyTerms)?;

            check_limits(&result)?;

            Ok(result)
        }

        Expression::Power(base, exponent) => {
            if *exponent > MAX_DEGREE {
                return Err(ExpandError::ExponentTooLarge);
            }
            let base = expand_inner(base, variables)?;

            let mut result = Polynomial::constant(variables.to_vec(), rational(1, 1));

            check_limits(&result)?;

            for _ in 0..*exponent {
                result = result
                    .multiply_with_limit(&base, MAX_TERMS)
                    .ok_or(ExpandError::TooManyTerms)?;

                check_limits(&result)?;
            }

            Ok(result)
        }
    }
}

fn rational(numerator: i64, denominator: i64) -> Rational {
    Rational::new(numerator.into(), denominator.into()).unwrap()
}

fn check_limits(polynomial: &Polynomial) -> Result<(), ExpandError> {
    if polynomial.term_count() > MAX_TERMS {
        return Err(ExpandError::TooManyTerms);
    }

    if polynomial.max_degree() > MAX_DEGREE {
        return Err(ExpandError::DegreeLimitExceeded);
    }

    if polynomial.max_coefficient_bits() > MAX_COEFFICIENT_BITS {
        return Err(ExpandError::CoefficientTooLarge);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    type Node = Box<Expression>;

    fn num(n: u32) -> Node {
        Box::new(Expression::Number(BigInt::from(n)))
    }

    fn var(name: &str) -> Node {
        Box::new(Expression::Variable(name.to_string()))
    }

    fn neg(a: Node) -> Node {
        Box::new(Expression::Negate(a))
    }

    fn add(a: Node, b: Node) -> Node {
        Box::new(Expression::Add(a, b))
    }

    fn sub(a: Node, b: Node) -> Node {
        Box::new(Expression::Subtract(a, b))
    }

    fn mul(a: Node, b: Node) -> Node {
        Box::new(Expression::Multiply(a, b))
    }

    fn div(a: Node, b: Node) -> Node {
        Box::new(Expression::Divide(a, b))
    }

    fn pow(a: Node, exponent: u32) -> Node {
        Box::new(Expression::Power(a, exponent))
    }

    /// Sum of `count` different variables: `a0 + a1 + ...`.
    fn sum_of_variables(prefix: &str, count: u32) -> Node {
        (1..count).fold(var(&format!("{prefix}0")), |sum, i| {
            add(sum, var(&format!("{prefix}{i}")))
        })
    }

    #[track_caller]
    fn assert_expands(expression: Node, expected: &str) {
        assert_eq!(expand(&expression).unwrap().to_string(), expected);
    }

    #[track_caller]
    fn assert_error(expression: Node, expected: ExpandError) {
        assert_eq!(expand(&expression).map(|p| p.term_count()), Err(expected));
    }

    #[test]
    fn expands_specification_examples() {
        assert_expands(pow(add(var("x"), num(1)), 2), "x^2 + 2*x + 1");
        assert_expands(
            pow(sub(div(var("x"), num(2)), div(var("y"), num(3))), 2),
            "1/4*x^2 - 1/3*x*y + 1/9*y^2",
        );
        let sum = add(var("x"), mul(num(2), var("y")));
        assert_expands(
            pow(sub(sum, mul(num(3), var("z"))), 3),
            "x^3 + 6*x^2*y - 9*x^2*z + 12*x*y^2 - 36*x*y*z \
             + 27*x*z^2 + 8*y^3 - 36*y^2*z + 54*y*z^2 - 27*z^3",
        );
    }

    #[test]
    fn expands_each_kind_of_node() {
        assert_expands(num(7), "7");
        assert_expands(var("x"), "x");
        assert_expands(neg(add(var("x"), num(1))), "-x - 1");
        assert_expands(add(var("y"), var("x")), "x + y");
        assert_expands(sub(num(1), var("x")), "-x + 1");
        assert_expands(mul(var("x"), sub(var("x"), num(1))), "x^2 - x");
        assert_expands(sub(var("x"), var("x")), "0");
    }

    #[test]
    fn power_zero_is_one_even_for_zero() {
        assert_expands(pow(add(var("x"), num(1)), 0), "1");
        assert_expands(pow(num(0), 0), "1");
        assert_expands(pow(sub(var("x"), var("x")), 0), "1");
    }

    #[test]
    fn divisor_can_be_any_expression_without_variables() {
        assert_expands(div(var("x"), sub(num(3), num(1))), "1/2*x");
        assert_expands(div(var("x"), neg(div(num(2), num(3)))), "-3/2*x");
        assert_expands(div(num(0), num(5)), "0");
    }

    #[test]
    fn division_by_zero_is_an_error() {
        assert_error(div(var("x"), num(0)), ExpandError::DivisionByZero);
        assert_error(
            div(var("x"), sub(num(1), num(1))),
            ExpandError::DivisionByZero,
        );
        assert_error(div(num(0), num(0)), ExpandError::DivisionByZero);
    }

    #[test]
    fn errors_are_not_hidden_by_surrounding_operations() {
        let invalid = || div(num(1), num(0));
        assert_error(mul(num(0), invalid()), ExpandError::DivisionByZero);
        assert_error(pow(invalid(), 0), ExpandError::DivisionByZero);
    }

    #[test]
    fn divisor_with_variables_is_an_error() {
        assert_error(div(var("x"), var("y")), ExpandError::VariableDivisor);
        assert_error(div(var("x"), var("x")), ExpandError::VariableDivisor);
        // The divisor equals 2, but it is written with a variable.
        let two = add(sub(var("y"), var("y")), num(2));
        assert_error(div(var("x"), two), ExpandError::VariableDivisor);
    }

    #[test]
    fn exponent_limit_is_1000() {
        assert_expands(pow(var("x"), 1_000), "x^1000");
        assert_error(pow(var("x"), 1_001), ExpandError::ExponentTooLarge);
        assert_error(pow(num(1), u32::MAX), ExpandError::ExponentTooLarge);
    }

    #[test]
    fn total_degree_limit_is_1000() {
        let x1000 = || pow(var("x"), 1_000);
        assert_error(mul(x1000(), var("x")), ExpandError::DegreeLimitExceeded);
        assert_error(mul(x1000(), var("y")), ExpandError::DegreeLimitExceeded);
        let nested = pow(pow(pow(x1000(), 1_000), 1_000), 1_000);
        assert_error(nested, ExpandError::DegreeLimitExceeded);
    }

    #[test]
    fn term_limit_is_10000() {
        let accepted = mul(sum_of_variables("a", 100), sum_of_variables("b", 100));
        assert_eq!(expand(&accepted).unwrap().term_count(), 10_000);
        let rejected = mul(sum_of_variables("a", 100), sum_of_variables("b", 101));
        assert_error(rejected, ExpandError::TooManyTerms);
    }

    #[test]
    fn huge_product_is_rejected_before_it_is_complete() {
        // The complete product would have 71,166,096 terms.
        let a = pow(sum_of_variables("a", 4), 35);
        let b = pow(sum_of_variables("b", 4), 35);
        assert_error(mul(a, b), ExpandError::TooManyTerms);
    }

    #[test]
    fn number_size_limit_is_100000_bits() {
        // 2^99999 has exactly 100,000 bits.
        let largest = || mul(pow(pow(num(2), 1_000), 99), pow(num(2), 999));
        assert!(expand(&largest()).is_ok());
        assert_error(mul(largest(), num(2)), ExpandError::CoefficientTooLarge);
        let tiny = div(num(1), largest());
        assert_error(div(tiny, num(2)), ExpandError::CoefficientTooLarge);
    }
}
