// Exercise 007
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Format a string with `format!` and print it.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 007");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_string() {
        let name = "Rust";
        let formatted = format!("Hello, {}!", name);
        assert_eq!(formatted, "Hello, Rust!");
    }

    #[test]
    fn test_format_with_numbers() {
        let x = 42;
        let y = 10;
        let formatted = format!("x = {}, y = {}", x, y);
        assert_eq!(formatted, "x = 42, y = 10");
    }

    #[test]
    fn test_format_multiple_args() {
        let formatted = format!("{}{}{}", "a", "b", "c");
        assert_eq!(formatted, "abc");
    }
}
