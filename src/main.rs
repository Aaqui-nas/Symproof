mod expand;
mod expression;
mod polynomial;
mod rational;

use expand::expand;
use expression::Expression::{
    self, Add, Divide, Multiply, Negate, Number, Power, Subtract, Variable,
};
use num_bigint::BigInt;
use polynomial::Polynomial;
use rational::Rational;

fn main() {
    println!("{:?}", Rational::new(BigInt::from(3), BigInt::from(4)));
    println!("{:?}", Rational::new(BigInt::from(1), BigInt::from(0)));
    println!("{}", gcd(BigInt::from(48), BigInt::from(18)));
    println!("{}", divides(3, 4));

    let a = Rational::new(BigInt::from(1), BigInt::from(2)).unwrap();
    let b = Rational::new(BigInt::from(1), BigInt::from(3)).unwrap();
    println!("{}", &a + &b);
    println!("{:?}", &a / &b);

    let variables = vec!["x".to_string()];
    let one = Rational::new(BigInt::from(1), BigInt::from(1)).unwrap();
    let x = Polynomial::variable(variables.clone(), 0);
    let x_plus_1 = &x + &Polynomial::constant(variables, one);
    println!("{}", &x_plus_1 * &x_plus_1);

    let variable = |name: &str| Box::new(Variable(name.to_string()));
    let number = |n: u32| Box::new(Number(BigInt::from(n)));

    // (x + 1)^2
    show(Power(Box::new(Add(variable("x"), number(1))), 2));

    // (x/2 - y/3)^2
    let half_x = Box::new(Divide(variable("x"), number(2)));
    let third_y = Box::new(Divide(variable("y"), number(3)));
    show(Power(Box::new(Subtract(half_x, third_y)), 2));

    // (x + 2*y - 3*z)^3
    let two_y = Box::new(Multiply(number(2), variable("y")));
    let three_z = Box::new(Multiply(number(3), variable("z")));
    let sum = Box::new(Add(variable("x"), two_y));
    show(Power(Box::new(Subtract(sum, three_z)), 3));

    // -x / 0
    show(Divide(Box::new(Negate(variable("x"))), number(0)));
}

fn show(expression: Expression) {
    match expand(&expression) {
        Ok(polynomial) => println!("{polynomial}"),
        Err(error) => println!("error: {error:?}"),
    }
}

fn divides(d: u64, n: u64) -> bool {
    n.is_multiple_of(d)
}

fn gcd(mut a: BigInt, mut b: BigInt) -> BigInt {
    while b != BigInt::ZERO {
        let remainder = a % &b;
        a = b;
        b = remainder;
    }
    if a < BigInt::ZERO { -a } else { a }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn big(n: i64) -> BigInt {
        BigInt::from(n)
    }

    #[test]
    fn three_divides_twelve() {
        assert!(divides(3, 12));
    }

    #[test]
    fn five_does_not_divide_twelve() {
        assert!(!divides(5, 12));
    }

    #[test]
    fn larger_number_does_not_divide_smaller_positive_number() {
        assert!(!divides(12, 3));
    }

    #[test]
    fn seven_divides_zero() {
        assert!(divides(7, 0));
    }

    #[test]
    fn zero_does_not_divide_positive_numbers() {
        for n in [1, 12, u64::MAX] {
            assert!(!divides(0, n), "0 should not divide {n}");
        }
    }

    #[test]
    fn zero_divides_zero() {
        assert!(divides(0, 0));
    }

    #[test]
    fn one_divides_every_number() {
        for n in [0, 1, 2, 17, u64::MAX] {
            assert!(divides(1, n), "1 should divide {n}");
        }
    }

    #[test]
    fn every_positive_number_divides_itself() {
        for n in [1, 2, 17, u64::MAX] {
            assert!(divides(n, n), "{n} should divide itself");
        }
    }

    #[test]
    fn gcd_of_48_and_18_is_6() {
        assert_eq!(gcd(big(48), big(18)), big(6));
    }

    #[test]
    fn gcd_accepts_smaller_number_first() {
        assert_eq!(gcd(big(18), big(48)), big(6));
    }

    #[test]
    fn gcd_of_coprime_numbers_is_one() {
        assert_eq!(gcd(big(35), big(64)), big(1));
    }

    #[test]
    fn gcd_with_zero_as_second_argument_is_the_first() {
        assert_eq!(gcd(big(12), big(0)), big(12));
    }

    #[test]
    fn gcd_with_zero_as_first_argument_is_the_second() {
        assert_eq!(gcd(big(0), big(12)), big(12));
    }

    #[test]
    fn gcd_of_zero_and_zero_is_zero_by_convention() {
        assert_eq!(gcd(big(0), big(0)), big(0));
    }

    #[test]
    fn gcd_is_never_negative() {
        for (a, b) in [(-48, 18), (48, -18), (-48, -18)] {
            assert_eq!(gcd(big(a), big(b)), big(6), "gcd({a}, {b})");
        }
    }

    #[test]
    fn gcd_of_zero_and_negative_number_is_positive() {
        assert_eq!(gcd(big(-12), big(0)), big(12));
        assert_eq!(gcd(big(0), big(-12)), big(12));
    }

    #[test]
    fn gcd_handles_numbers_larger_than_u64() {
        let power = big(2).pow(100);
        assert!(power > BigInt::from(u64::MAX));
        assert_eq!(gcd(&power * 3, &power * 5), power);
    }

    #[test]
    fn gcd_matches_exhaustive_search_on_small_numbers() {
        for a in 1..=30 {
            for b in 1..=30 {
                let mut expected = 1;
                for d in 1..=30 {
                    if divides(d, a) && divides(d, b) {
                        expected = d;
                    }
                }
                let result = gcd(BigInt::from(a), BigInt::from(b));
                assert_eq!(result, BigInt::from(expected), "gcd({a}, {b})");
            }
        }
    }
}
