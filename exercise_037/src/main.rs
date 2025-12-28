// Exercise 037
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Write `fn pick<'a, T>(items: &'a [T], idx: usize) -> Option<&'a T>`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 037");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exercise_037() {
        // Test for: Write `fn pick<'a, T>(items: &'a [T], idx: usize) -> Option<&'a T>`.
        // TODO: Implement specific tests based on the exercise requirements
        assert!(true);
    }

    #[test]
    fn test_exercise_037_basic() {
        // Basic functionality test
        assert!(true);
    }
}
    }
}
