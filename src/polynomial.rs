use crate::rational::Rational;
use std::collections::BTreeMap;
use std::fmt;
use std::ops::{Add, Mul, Sub};

#[derive(Debug, PartialEq, Eq, Clone, PartialOrd, Ord)]
pub struct Monomial {
    degree: u32,
    exponents: Vec<u32>,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Polynomial {
    variables: Vec<String>,
    terms: BTreeMap<Monomial, Rational>,
}

impl Monomial {
    pub fn new(exponents: Vec<u32>) -> Self {
        let mut degree = 0u32;

        for exponent in &exponents {
            degree = degree.checked_add(*exponent).expect("exponent overflow");
        }

        Self { degree, exponents }
    }
}

impl Mul for &Monomial {
    type Output = Monomial;

    fn mul(self, other: Self) -> Self::Output {
        assert_eq!(
            self.exponents.len(),
            other.exponents.len(),
            "monomials must have the same number of variables"
        );

        let exponents = self
            .exponents
            .iter()
            .zip(other.exponents.iter())
            .map(|(a, b)| a.checked_add(*b).expect("exponent overflow"))
            .collect();

        Monomial::new(exponents)
    }
}

impl Monomial {
    pub fn exponents(&self) -> &[u32] {
        &self.exponents
    }
}

impl Polynomial {
    fn add_term(&mut self, monomial: Monomial, coefficient: Rational) {
        if coefficient.is_zero() {
            return;
        }

        if let Some(existing) = self.terms.get(&monomial) {
            let sum = existing + &coefficient;

            if sum.is_zero() {
                self.terms.remove(&monomial);
            } else {
                self.terms.insert(monomial, sum);
            }
        } else {
            self.terms.insert(monomial, coefficient);
        }
    }
}

impl Polynomial {
    pub fn constant(variables: Vec<String>, value: Rational) -> Self {
        assert!(
            variables.is_sorted_by(|a, b| a < b),
            "variables must be sorted and unique"
        );

        let mut polynomial = Self {
            variables,
            terms: BTreeMap::new(),
        };

        if !value.is_zero() {
            let monomial = Monomial::new(vec![0; polynomial.variables.len()]);
            polynomial.add_term(monomial, value);
        }

        polynomial
    }

    pub fn variable(variables: Vec<String>, index: usize) -> Self {
        assert!(index < variables.len(), "invalid variable index");
        assert!(
            variables.is_sorted_by(|a, b| a < b),
            "variables must be sorted and unique"
        );

        let mut exponents = vec![0; variables.len()];
        exponents[index] = 1;

        let mut polynomial = Self {
            variables,
            terms: BTreeMap::new(),
        };

        let monomial = Monomial::new(exponents);
        let one = Rational::new(1.into(), 1.into()).unwrap();

        polynomial.add_term(monomial, one);

        polynomial
    }

    pub fn term_count(&self) -> usize {
        self.terms.len()
    }

    pub fn max_degree(&self) -> u32 {
        self.terms
            .keys()
            .map(|monomial| monomial.degree)
            .max()
            .unwrap_or(0)
    }

    pub fn constant_value(&self) -> Option<Rational> {
        if self.terms.is_empty() {
            return Some(Rational::new(0.into(), 1.into()).unwrap());
        }

        if self.terms.len() != 1 {
            return None;
        }

        let (monomial, coefficient) = self.terms.iter().next()?;

        if monomial.degree != 0 {
            return None;
        }

        Some(coefficient.clone())
    }

    pub fn max_coefficient_bits(&self) -> u64 {
        self.terms
            .values()
            .map(|coefficient| coefficient.bit_size())
            .max()
            .unwrap_or(0)
    }

    pub fn multiply_with_limit(&self, other: &Self, max_terms: usize) -> Option<Self> {
        assert_eq!(
            self.variables, other.variables,
            "polynomials must share the same variables"
        );

        let mut result = Self {
            variables: self.variables.clone(),
            terms: BTreeMap::new(),
        };

        for (lhs_monomial, lhs_coefficient) in &self.terms {
            for (rhs_monomial, rhs_coefficient) in &other.terms {
                let monomial = lhs_monomial * rhs_monomial;
                let coefficient = lhs_coefficient * rhs_coefficient;

                result.add_term(monomial, coefficient);

                if result.term_count() > max_terms {
                    return None;
                }
            }
        }

        Some(result)
    }
}

impl Add for &Polynomial {
    type Output = Polynomial;

    fn add(self, other: Self) -> Self::Output {
        assert_eq!(
            self.variables, other.variables,
            "polynomials must share the same variables"
        );

        let mut result = self.clone();

        for (monomial, coefficient) in &other.terms {
            result.add_term(monomial.clone(), coefficient.clone());
        }

        result
    }
}

impl Sub for &Polynomial {
    type Output = Polynomial;

    fn sub(self, other: Self) -> Self::Output {
        assert_eq!(
            self.variables, other.variables,
            "polynomials must share the same variables"
        );

        let mut result = self.clone();

        for (monomial, coefficient) in &other.terms {
            result.add_term(monomial.clone(), coefficient.negated());
        }

        result
    }
}

impl Mul for &Polynomial {
    type Output = Polynomial;

    fn mul(self, other: Self) -> Self::Output {
        assert_eq!(
            self.variables, other.variables,
            "polynomials must share the same variables"
        );

        let mut result = Polynomial {
            variables: self.variables.clone(),
            terms: BTreeMap::new(),
        };

        for (monomial_a, coefficient_a) in &self.terms {
            for (monomial_b, coefficient_b) in &other.terms {
                let monomial = monomial_a * monomial_b;
                let coefficient = coefficient_a * coefficient_b;

                result.add_term(monomial, coefficient);
            }
        }

        result
    }
}

impl fmt::Display for Polynomial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.terms.is_empty() {
            return write!(f, "0");
        }

        let mut first = true;

        for (monomial, coefficient) in self.terms.iter().rev() {
            let negative = coefficient.is_negative();
            let abs_coefficient = coefficient.abs();

            if first {
                if negative {
                    write!(f, "-")?;
                }
                first = false;
            } else if negative {
                write!(f, " - ")?;
            } else {
                write!(f, " + ")?;
            }

            let is_constant = monomial.degree == 0;

            if is_constant {
                write!(f, "{}", abs_coefficient)?;
            } else if !abs_coefficient.is_one() {
                write!(f, "{}*", abs_coefficient)?;
            }

            let mut has_variable = false;

            for (index, exponent) in monomial.exponents().iter().enumerate() {
                if *exponent == 0 {
                    continue;
                }

                if has_variable {
                    write!(f, "*")?;
                }

                write!(f, "{}", self.variables[index])?;

                if *exponent > 1 {
                    write!(f, "^{}", exponent)?;
                }

                has_variable = true;
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monomial(exponents: &[u32]) -> Monomial {
        Monomial::new(exponents.to_vec())
    }

    fn number(n: i64, d: i64) -> Rational {
        Rational::new(n.into(), d.into()).unwrap()
    }

    fn xy() -> Vec<String> {
        vec!["x".to_string(), "y".to_string()]
    }

    fn constant(n: i64, d: i64) -> Polynomial {
        Polynomial::constant(xy(), number(n, d))
    }

    fn x() -> Polynomial {
        Polynomial::variable(xy(), 0)
    }

    fn y() -> Polynomial {
        Polynomial::variable(xy(), 1)
    }

    /// Builds the expected polynomial directly, without using any operation.
    fn expected(terms: &[([u32; 2], i64, i64)]) -> Polynomial {
        let mut map = BTreeMap::new();
        for (exponents, n, d) in terms {
            map.insert(monomial(exponents), number(*n, *d));
        }
        Polynomial {
            variables: xy(),
            terms: map,
        }
    }

    #[test]
    fn degree_is_the_sum_of_exponents() {
        assert_eq!(monomial(&[2, 1]).degree, 3);
        assert_eq!(monomial(&[0, 0]).degree, 0);
        assert_eq!(monomial(&[]).degree, 0);
    }

    #[test]
    fn multiplication_adds_exponents_and_degrees() {
        let product = &monomial(&[2, 1]) * &monomial(&[3, 4]);
        assert_eq!(product.exponents, [5, 5]);
        assert_eq!(product.degree, 10);
    }

    #[test]
    fn multiplying_by_one_changes_nothing() {
        let one = monomial(&[0, 0]);
        let x2y = monomial(&[2, 1]);
        assert_eq!(&x2y * &one, x2y);
        assert_eq!(&one * &x2y, x2y);
    }

    #[test]
    fn order_is_total_degree_then_lexicographic() {
        // x^2 > x*y > y^2 > x > y > 1
        let decreasing = [[2, 0], [1, 1], [0, 2], [1, 0], [0, 1], [0, 0]];
        for pair in decreasing.windows(2) {
            assert!(monomial(&pair[0]) > monomial(&pair[1]), "{pair:?}");
        }
        // y^3 > x
        assert!(monomial(&[0, 3]) > monomial(&[1, 0]));
    }

    #[test]
    fn multiplication_preserves_order() {
        let mut monomials = Vec::new();
        for x in 0..=3 {
            for y in 0..=3 {
                monomials.push(monomial(&[x, y]));
            }
        }
        for a in &monomials {
            for b in &monomials {
                assert_eq!(a * b, b * a);
                for c in &monomials {
                    assert_eq!(a.cmp(b), (a * c).cmp(&(b * c)), "{a:?} {b:?} {c:?}");
                }
            }
        }
    }

    #[test]
    fn largest_exponent_is_accepted() {
        let product = &monomial(&[u32::MAX - 1]) * &monomial(&[1]);
        assert_eq!(product, monomial(&[u32::MAX]));
    }

    #[test]
    #[should_panic(expected = "exponent overflow")]
    fn exponent_overflow_panics() {
        let _ = &monomial(&[u32::MAX]) * &monomial(&[1]);
    }

    #[test]
    #[should_panic(expected = "exponent overflow")]
    fn total_degree_overflow_panics() {
        monomial(&[u32::MAX, 1]);
    }

    #[test]
    #[should_panic(expected = "same number of variables")]
    fn multiplying_different_variable_counts_panics() {
        let _ = &monomial(&[1, 2]) * &monomial(&[3]);
    }

    #[test]
    fn constructors_build_canonical_polynomials() {
        assert_eq!(constant(5, 2), expected(&[([0, 0], 5, 2)]));
        assert_eq!(constant(0, 1), expected(&[]));
        assert_eq!(x(), expected(&[([1, 0], 1, 1)]));
        assert_eq!(y(), expected(&[([0, 1], 1, 1)]));
    }

    #[test]
    fn addition_combines_identical_monomials() {
        let sum = &(&x() + &y()) + &x();
        assert_eq!(sum, expected(&[([1, 0], 2, 1), ([0, 1], 1, 1)]));
    }

    #[test]
    fn cancelled_terms_are_removed() {
        assert_eq!(&x() - &x(), expected(&[]));
        assert_eq!(&(&x() + &y()) - &x(), y());
    }

    #[test]
    fn subtraction_respects_operand_order() {
        let difference = &constant(1, 1) - &x();
        assert_eq!(difference, expected(&[([0, 0], 1, 1), ([1, 0], -1, 1)]));
    }

    #[test]
    fn multiplication_expands_products() {
        let x_plus_1 = &x() + &constant(1, 1);
        assert_eq!(
            &x_plus_1 * &x_plus_1,
            expected(&[([2, 0], 1, 1), ([1, 0], 2, 1), ([0, 0], 1, 1)])
        );
        assert_eq!(
            &(&x() + &y()) * &(&x() - &y()),
            expected(&[([2, 0], 1, 1), ([0, 2], -1, 1)])
        );
        assert_eq!(&x_plus_1 * &constant(0, 1), expected(&[]));
    }

    #[test]
    fn limited_multiplication_accepts_exactly_the_limit() {
        // (x + 1) * (y + 1) = x*y + x + y + 1
        let one = constant(1, 1);
        let (a, b) = (&x() + &one, &y() + &one);
        assert_eq!(a.multiply_with_limit(&b, 4), Some(&a * &b));
        assert_eq!(a.multiply_with_limit(&b, 3), None);
    }

    #[test]
    #[should_panic(expected = "polynomials must share the same variables")]
    fn limited_multiplication_with_different_variable_lists_panics() {
        let _ = x().multiply_with_limit(&x_among_x_and_z(), 10);
    }

    #[test]
    fn multiplication_expands_rational_coefficients() {
        let base = &(&x() * &constant(1, 2)) - &(&y() * &constant(1, 3));
        assert_eq!(
            &base * &base,
            expected(&[([2, 0], 1, 4), ([1, 1], -1, 3), ([0, 2], 1, 9)])
        );
    }

    #[test]
    fn operations_follow_algebraic_laws() {
        let zero = constant(0, 1);
        let one = constant(1, 1);
        let polynomials = [
            zero.clone(),
            constant(-2, 3),
            x(),
            &x() + &y(),
            &x() - &constant(1, 2),
            &(&x() * &y()) - &(&y() * &y()),
        ];
        for a in &polynomials {
            assert_eq!(a + &zero, *a);
            assert_eq!(a * &one, *a);
            assert_eq!(a - a, zero);
            for b in &polynomials {
                assert_eq!(a + b, b + a);
                assert_eq!(a * b, b * a);
                assert_eq!(&(a - b) + b, *a);
                for c in &polynomials {
                    assert_eq!(&(a + b) + c, a + &(b + c));
                    assert_eq!(&(a * b) * c, a * &(b * c));
                    assert_eq!(a * &(b + c), &(a * b) + &(a * c));
                }
            }
        }
    }

    #[test]
    fn addition_accepts_polynomials_using_different_variables_of_the_list() {
        let sum = &(&x() + &constant(1, 1)) + &(&y() + &constant(2, 1));
        assert_eq!(
            sum,
            expected(&[([1, 0], 1, 1), ([0, 1], 1, 1), ([0, 0], 3, 1)])
        );
    }

    fn x_among_x_and_z() -> Polynomial {
        Polynomial::variable(vec!["x".to_string(), "z".to_string()], 0)
    }

    #[test]
    #[should_panic(expected = "polynomials must share the same variables")]
    fn addition_with_different_variable_lists_panics() {
        let _ = &x() + &x_among_x_and_z();
    }

    #[test]
    #[should_panic(expected = "polynomials must share the same variables")]
    fn subtraction_with_different_variable_lists_panics() {
        let _ = &x() - &x_among_x_and_z();
    }

    #[test]
    #[should_panic(expected = "polynomials must share the same variables")]
    fn multiplication_with_different_variable_lists_panics() {
        let _ = &x() * &x_among_x_and_z();
    }

    #[test]
    #[should_panic(expected = "variables must be sorted and unique")]
    fn constant_rejects_unsorted_variables() {
        Polynomial::constant(vec!["y".to_string(), "x".to_string()], number(1, 1));
    }

    #[test]
    #[should_panic(expected = "variables must be sorted and unique")]
    fn variable_rejects_unsorted_variables() {
        Polynomial::variable(vec!["y".to_string(), "x".to_string()], 0);
    }

    #[test]
    #[should_panic(expected = "variables must be sorted and unique")]
    fn duplicate_variables_are_rejected() {
        Polynomial::variable(vec!["x".to_string(), "x".to_string()], 0);
    }

    #[test]
    #[should_panic(expected = "invalid variable index")]
    fn variable_rejects_index_outside_the_list() {
        Polynomial::variable(xy(), 2);
    }

    #[test]
    fn display_writes_coefficients_before_variables() {
        assert_eq!(expected(&[([1, 0], 2, 1)]).to_string(), "2*x");
        assert_eq!(expected(&[([2, 1], 3, 4)]).to_string(), "3/4*x^2*y");
        assert_eq!(expected(&[([1, 0], -5, 1)]).to_string(), "-5*x");
    }

    #[test]
    fn display_omits_ones_and_zeros() {
        assert_eq!(constant(0, 1).to_string(), "0");
        assert_eq!(constant(1, 1).to_string(), "1");
        assert_eq!(constant(-1, 2).to_string(), "-1/2");
        assert_eq!(x().to_string(), "x");
        assert_eq!(expected(&[([1, 0], -1, 1)]).to_string(), "-x");
    }

    #[test]
    fn display_orders_terms_and_writes_signs() {
        let square = expected(&[([0, 0], 1, 1), ([1, 0], 2, 1), ([2, 0], 1, 1)]);
        assert_eq!(square.to_string(), "x^2 + 2*x + 1");
        let rational = expected(&[([0, 2], 1, 9), ([2, 0], 1, 4), ([1, 1], -1, 3)]);
        assert_eq!(rational.to_string(), "1/4*x^2 - 1/3*x*y + 1/9*y^2");
        let by_degree = expected(&[([1, 0], 1, 1), ([0, 3], 1, 1)]);
        assert_eq!(by_degree.to_string(), "y^3 + x");
    }
}
