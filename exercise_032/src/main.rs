// Exercise 032
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Write `struct Holder<'a> { s: &'a str }` and use it safely.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 032");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exercise_032() {
        // Test for: Write `struct Holder<'a> { s: &'a str }` and use it safely.
        // TODO: Implement specific tests based on the exercise requirements
        assert!(true);
    }

    #[test]
    fn test_exercise_032_basic() {
        // Basic functionality test
        assert!(true);
    }
}
    }
}
