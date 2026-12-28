fn main() {
    println!("{}", gcd(48, 18));
    println!("{}", divides(3, 4));
}

fn divides(d: u64, n: u64) -> bool {
    n.is_multiple_of(d)
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let res = a % b;
        a = b;
        b = res;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(gcd(48, 18), 6);
    }

    #[test]
    fn gcd_accepts_smaller_number_first() {
        assert_eq!(gcd(18, 48), 6);
    }

    #[test]
    fn gcd_of_coprime_numbers_is_one() {
        assert_eq!(gcd(35, 64), 1);
    }

    #[test]
    fn gcd_with_zero_as_second_argument_is_the_first() {
        assert_eq!(gcd(12, 0), 12);
    }

    #[test]
    fn gcd_with_zero_as_first_argument_is_the_second() {
        assert_eq!(gcd(0, 12), 12);
    }

    #[test]
    fn gcd_of_zero_and_zero_is_zero_by_convention() {
        assert_eq!(gcd(0, 0), 0);
    }

    #[test]
    fn gcd_handles_largest_u64() {
        assert_eq!(gcd(u64::MAX, u64::MAX), u64::MAX);
        assert_eq!(gcd(u64::MAX, u64::MAX - 1), 1);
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
                assert_eq!(gcd(a, b), expected, "gcd({a}, {b})");
            }
        }
    }
}
