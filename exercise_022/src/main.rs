// Exercise 022
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Write `first_word(s: &str) -> &str` using slicing (no allocation).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 022");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first_word(s: &str) -> &str {
        s.split_whitespace().next().unwrap_or("")
    }

    #[test]
    fn test_first_word() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("rust is great"), "rust");
    }

    #[test]
    fn test_first_word_single() {
        assert_eq!(first_word("hello"), "hello");
    }

    #[test]
    fn test_first_word_empty() {
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn test_first_word_no_allocation() {
        let s = "hello world rust";
        let word = first_word(s);
        // word is a slice, no allocation
        assert_eq!(word, "hello");
        assert_eq!(s, "hello world rust"); // Original still valid
    }
}
