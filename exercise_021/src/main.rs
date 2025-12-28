// Exercise 021
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Write `first_char(s: &str) -> Option<char>` (Unicode-safe).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 021");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first_char(s: &str) -> Option<char> {
        s.chars().next()
    }

    #[test]
    fn test_first_char_some() {
        assert_eq!(first_char("hello"), Some('h'));
        assert_eq!(first_char("world"), Some('w'));
    }

    #[test]
    fn test_first_char_empty() {
        assert_eq!(first_char(""), None);
    }

    #[test]
    fn test_first_char_unicode() {
        assert_eq!(first_char("🚀"), Some('🚀'));
        assert_eq!(first_char("ñ"), Some('ñ'));
        assert_eq!(first_char("中"), Some('中'));
    }

    #[test]
    fn test_first_char_multibyte() {
        let s = "hello";
        assert_eq!(first_char(s), Some('h'));
        // Original string is still valid (we borrowed)
        assert_eq!(s, "hello");
    }
}
