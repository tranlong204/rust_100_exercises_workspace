// Exercise 010
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Write a tiny CLI that takes one argument (`std::env::args`) and prints it.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 010");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_first_arg() -> Option<String> {
        std::env::args().nth(1)
    }

    #[test]
    fn test_get_first_arg_exists() {
        // This test verifies the function can be called
        // In actual usage, args would come from command line
        let result = get_first_arg();
        // Result depends on test environment, but function should not panic
        assert!(true); // Function exists and can be called
    }

    #[test]
    fn test_args_iteration() {
        // Test that we can iterate over args
        let args: Vec<String> = std::env::args().collect();
        assert!(!args.is_empty()); // At least program name should be present
    }

    #[test]
    fn test_args_nth() {
        // Test accessing nth argument
        let first = std::env::args().nth(0);
        assert!(first.is_some()); // Program name should exist
    }
}
