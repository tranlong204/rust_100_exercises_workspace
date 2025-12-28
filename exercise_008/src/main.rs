// Exercise 008
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Write `swap_two(mut a: i32, mut b: i32) -> (i32, i32)` using tuple return.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 008");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn swap_two(mut a: i32, mut b: i32) -> (i32, i32) {
        let temp = a;
        a = b;
        b = temp;
        (a, b)
    }

    #[test]
    fn test_swap_two() {
        let (a, b) = swap_two(1, 2);
        assert_eq!(a, 2);
        assert_eq!(b, 1);
    }

    #[test]
    fn test_swap_two_same_values() {
        let (a, b) = swap_two(5, 5);
        assert_eq!(a, 5);
        assert_eq!(b, 5);
    }

    #[test]
    fn test_swap_two_negative() {
        let (a, b) = swap_two(-10, 20);
        assert_eq!(a, 20);
        assert_eq!(b, -10);
    }
}
