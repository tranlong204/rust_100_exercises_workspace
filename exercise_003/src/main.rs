// Exercise 003
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Parse an `i64` from stdin using `Result` (no unwrap).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 003");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_i64_success() {
        // Test successful parsing
        let result: Result<i64, _> = "42".parse();
        assert_eq!(result, Ok(42));
        
        let result2: Result<i64, _> = "-100".parse();
        assert_eq!(result2, Ok(-100));
    }

    #[test]
    fn test_parse_i64_error() {
        // Test parsing error (should return Result, not panic)
        let result: Result<i64, _> = "not a number".parse();
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_i64_empty() {
        // Test empty string
        let result: Result<i64, _> = "".parse();
        assert!(result.is_err());
    }
}
