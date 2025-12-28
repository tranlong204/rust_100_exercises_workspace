// Exercise 046
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Implement `enum ApiError` and use a `thiserror`-style pattern (without crates).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 046");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exercise_046() {
        // Test for: Implement `enum ApiError` and use a `thiserror`-style pattern (without crates).
        // TODO: Implement specific tests based on the exercise requirements
        assert!(true);
    }

    #[test]
    fn test_exercise_046_basic() {
        // Basic functionality test
        assert!(true);
    }
}
    }
}
