use crate::gcd;
use num_bigint::BigInt;
use std::fmt;
use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Rational {
    numerator: BigInt,
    denominator: BigInt,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RationalError {
    ZeroDenominator,
    DivisionByZero,
}

impl Rational {
    pub fn new(numerator: BigInt, denominator: BigInt) -> Result<Self, RationalError> {
        if denominator == BigInt::ZERO {
            return Err(RationalError::ZeroDenominator);
        }

        let gcd = gcd(numerator.clone(), denominator.clone());

        let mut numerator = numerator / &gcd;
        let mut denominator = denominator / &gcd;

        if denominator < BigInt::ZERO {
            numerator = -numerator;
            denominator = -denominator;
        }

        Ok(Self {
            numerator,
            denominator,
        })
    }

    pub fn is_zero(&self) -> bool {
        self.numerator == 0.into()
    }

    pub fn is_negative(&self) -> bool {
        self.numerator < 0.into()
    }

    pub fn is_one(&self) -> bool {
        self.numerator == 1.into() && self.denominator == 1.into()
    }

    pub fn abs(&self) -> Self {
        if self.is_negative() {
            self.negated()
        } else {
            self.clone()
        }
    }

    pub fn negated(&self) -> Self {
        Self {
            numerator: -self.numerator.clone(),
            denominator: self.denominator.clone(),
        }
    }

    pub fn bit_size(&self) -> u64 {
        self.numerator.bits().max(self.denominator.bits())
    }
}

impl Add for &Rational {
    type Output = Rational;

    fn add(self, other: Self) -> Self::Output {
        let numerator = &self.numerator * &other.denominator + &other.numerator * &self.denominator;

        let denominator = &self.denominator * &other.denominator;

        Rational::new(numerator, denominator).expect("Rational denominators cannot be zero")
    }
}

impl Sub for &Rational {
    type Output = Rational;

    fn sub(self, other: Self) -> Self::Output {
        let numerator = &self.numerator * &other.denominator - &other.numerator * &self.denominator;

        let denominator = &self.denominator * &other.denominator;

        Rational::new(numerator, denominator).expect("Rational denominators cannot be zero")
    }
}

impl Mul for &Rational {
    type Output = Rational;

    fn mul(self, other: Self) -> Self::Output {
        let numerator = &self.numerator * &other.numerator;
        let denominator = &self.denominator * &other.denominator;

        Rational::new(numerator, denominator).expect("Rational denominators cannot be zero")
    }
}

impl Div for &Rational {
    type Output = Result<Rational, RationalError>;

    fn div(self, other: Self) -> Self::Output {
        if other.numerator == BigInt::ZERO {
            return Err(RationalError::DivisionByZero);
        }

        let numerator = &self.numerator * &other.denominator;
        let denominator = &self.denominator * &other.numerator;

        Rational::new(numerator, denominator)
    }
}

impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.denominator == BigInt::ONE {
            write!(f, "{}", self.numerator)
        } else {
            write!(f, "{}/{}", self.numerator, self.denominator)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn big(n: i64) -> BigInt {
        BigInt::from(n)
    }

    fn fraction(n: i64, d: i64) -> Rational {
        Rational::new(big(n), big(d)).unwrap()
    }

    fn sample_fractions() -> Vec<Rational> {
        let mut fractions = Vec::new();
        for n in -4..=4 {
            for d in 1..=4 {
                fractions.push(fraction(n, d));
            }
        }
        fractions
    }

    #[test]
    fn new_keeps_parts_of_canonical_fractions() {
        for (n, d) in [(3, 4), (-3, 4), (5, 1), (0, 1)] {
            let fraction = Rational::new(big(n), big(d)).unwrap();
            assert_eq!(fraction.numerator, big(n), "numerator of {n}/{d}");
            assert_eq!(fraction.denominator, big(d), "denominator of {n}/{d}");
        }
    }

    #[test]
    fn new_rejects_zero_denominator() {
        for n in [1, -1, 0] {
            let result = Rational::new(big(n), big(0));
            assert_eq!(result, Err(RationalError::ZeroDenominator), "{n}/0");
        }
    }

    #[test]
    fn new_accepts_parts_larger_than_u64() {
        let numerator = big(2).pow(100);
        let denominator = big(3).pow(100);
        let fraction = Rational::new(numerator.clone(), denominator.clone()).unwrap();
        assert_eq!(fraction.numerator, numerator);
        assert_eq!(fraction.denominator, denominator);
    }

    #[test]
    fn fractions_with_different_parts_are_not_equal() {
        let one_half = Rational::new(big(1), big(2));
        assert_ne!(one_half, Rational::new(big(1), big(3)));
        assert_ne!(one_half, Rational::new(big(-1), big(2)));
    }

    #[test]
    fn new_reduces_and_moves_sign_to_numerator() {
        for (n, d, reduced_n, reduced_d) in [
            (6, 8, 3, 4),
            (-6, 8, -3, 4),
            (3, -4, -3, 4),
            (-6, -8, 3, 4),
            (12, 4, 3, 1),
            (0, 5, 0, 1),
            (0, -5, 0, 1),
        ] {
            let fraction = Rational::new(big(n), big(d)).unwrap();
            assert_eq!(fraction.numerator, big(reduced_n), "numerator of {n}/{d}");
            assert_eq!(
                fraction.denominator,
                big(reduced_d),
                "denominator of {n}/{d}"
            );
        }
    }

    #[test]
    fn new_reduces_parts_larger_than_u64() {
        let factor = big(10).pow(50);
        let fraction = Rational::new(&factor * 6, &factor * -8).unwrap();
        assert_eq!(fraction.numerator, big(-3));
        assert_eq!(fraction.denominator, big(4));
    }

    #[test]
    fn new_is_canonical_and_preserves_value_on_small_numbers() {
        for n in -20..=20 {
            for d in -20..=20 {
                if d == 0 {
                    continue;
                }
                let fraction = Rational::new(big(n), big(d)).unwrap();
                assert!(fraction.denominator > big(0), "{n}/{d}");
                assert_eq!(
                    &fraction.numerator * d,
                    &fraction.denominator * n,
                    "value of {n}/{d}"
                );
                for k in 2..=20 {
                    let divides_both =
                        &fraction.numerator % k == big(0) && &fraction.denominator % k == big(0);
                    assert!(!divides_both, "{n}/{d} can still be divided by {k}");
                }
            }
        }
    }

    #[test]
    fn addition_gives_reduced_sum() {
        assert_eq!(&fraction(1, 2) + &fraction(1, 3), fraction(5, 6));
        assert_eq!(&fraction(1, 6) + &fraction(1, 3), fraction(1, 2));
        assert_eq!(&fraction(1, 2) + &fraction(-1, 2), fraction(0, 1));
    }

    #[test]
    fn subtraction_respects_operand_order() {
        assert_eq!(&fraction(1, 2) - &fraction(1, 3), fraction(1, 6));
        assert_eq!(&fraction(1, 3) - &fraction(1, 2), fraction(-1, 6));
    }

    #[test]
    fn multiplication_gives_reduced_product() {
        assert_eq!(&fraction(2, 3) * &fraction(3, 4), fraction(1, 2));
        assert_eq!(&fraction(-2, 3) * &fraction(5, 7), fraction(-10, 21));
        assert_eq!(&fraction(2, 3) * &fraction(0, 1), fraction(0, 1));
    }

    #[test]
    fn division_respects_operand_order_and_sign() {
        assert_eq!(&fraction(1, 2) / &fraction(1, 3), Ok(fraction(3, 2)));
        assert_eq!(&fraction(1, 3) / &fraction(1, 2), Ok(fraction(2, 3)));
        assert_eq!(&fraction(1, 2) / &fraction(-1, 3), Ok(fraction(-3, 2)));
        assert_eq!(&fraction(0, 1) / &fraction(2, 3), Ok(fraction(0, 1)));
    }

    #[test]
    fn division_by_zero_is_an_error() {
        for dividend in [fraction(1, 2), fraction(0, 1)] {
            let result = &dividend / &fraction(0, 1);
            assert_eq!(result, Err(RationalError::DivisionByZero), "{dividend} / 0");
        }
    }

    #[test]
    fn operations_stay_exact_beyond_u64() {
        let tiny = Rational::new(big(1), big(3).pow(100)).unwrap();
        let sum = &fraction(1, 1) + &tiny;
        assert_ne!(sum, fraction(1, 1));
        assert_eq!(&sum - &fraction(1, 1), tiny);
    }

    #[test]
    fn operations_follow_algebraic_laws() {
        let zero = fraction(0, 1);
        let one = fraction(1, 1);
        let fractions = sample_fractions();
        for a in &fractions {
            assert_eq!(a + &zero, *a, "{a} + 0");
            assert_eq!(a * &one, *a, "{a} * 1");
            assert_eq!(a - a, zero, "{a} - {a}");
            for b in &fractions {
                assert_eq!(a + b, b + a, "{a} + {b}");
                assert_eq!(a * b, b * a, "{a} * {b}");
                assert_eq!(&(a - b) + b, *a, "({a} - {b}) + {b}");
                if *b != zero {
                    let quotient = (a / b).unwrap();
                    assert_eq!(&quotient * b, *a, "({a} / {b}) * {b}");
                }
                for c in &fractions {
                    assert_eq!(&(a + b) + c, a + &(b + c), "sum of {a}, {b}, {c}");
                    assert_eq!(&(a * b) * c, a * &(b * c), "product of {a}, {b}, {c}");
                    assert_eq!(a * &(b + c), &(a * b) + &(a * c), "{a} * ({b} + {c})");
                }
            }
        }
    }

    #[test]
    fn display_hides_denominator_of_integers() {
        for (n, d, expected) in [
            (3, 4, "3/4"),
            (3, -4, "-3/4"),
            (10, 2, "5"),
            (-5, 1, "-5"),
            (0, 7, "0"),
        ] {
            assert_eq!(fraction(n, d).to_string(), expected);
        }
    }
}
