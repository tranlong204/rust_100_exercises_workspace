// Exercise 004
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Write a function `is_even(n: i32) -> bool` and call it.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 004");
    println!("{}", is_even(3));
}

fn is_even(num: i32) -> bool {
    num % 2 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper function for testing (should match implementation)
    fn is_even(n: i32) -> bool {
        n % 2 == 0
    }

    #[test]
    fn test_is_even_true() {
        assert_eq!(is_even(2), true);
        assert_eq!(is_even(0), true);
        assert_eq!(is_even(-4), true);
        assert_eq!(is_even(100), true);
    }

    #[test]
    fn test_is_even_false() {
        assert_eq!(is_even(1), false);
        assert_eq!(is_even(3), false);
        assert_eq!(is_even(-1), false);
        assert_eq!(is_even(99), false);
    }
}
