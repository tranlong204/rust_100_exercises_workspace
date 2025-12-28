// Exercise 027
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Show why returning `&str` from a function that creates a `String` fails (and fix design).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 027");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exercise_027() {
        // Test for: Show why returning `&str` from a function that creates a `String` fails (and fix design).
        // TODO: Implement specific tests based on the exercise requirements
        assert!(true);
    }

    #[test]
    fn test_exercise_027_basic() {
        // Basic functionality test
        assert!(true);
    }
}
    }
}
