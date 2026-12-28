fn main() {
    println!("{}", divides(3, 4));
}

fn divides(d: u64, n: u64) -> bool {
    n.is_multiple_of(d)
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
}
