// Exercise 036
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Create a function with two lifetimes and explain why they can’t be elided.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 036");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exercise_036() {
        // Test for: Create a function with two lifetimes and explain why they can’t be elided.
        // TODO: Implement specific tests based on the exercise requirements
        assert!(true);
    }

    #[test]
    fn test_exercise_036_basic() {
        // Basic functionality test
        assert!(true);
    }
}
    }
}
