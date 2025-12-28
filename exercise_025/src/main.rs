// Exercise 025
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Write `split_at_mid(s: &str) -> (&str, &str)` safely on UTF-8 boundaries.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 025");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split_at_mid(s: &str) -> (&str, &str) {
        let mid = s.len() / 2;
        // Find the nearest char boundary
        let mut char_boundary = 0;
        for (i, _) in s.char_indices() {
            if i >= mid {
                char_boundary = i;
                break;
            }
        }
        s.split_at(char_boundary)
    }

    #[test]
    fn test_split_at_mid_even() {
        let (left, right) = split_at_mid("hello");
        assert_eq!(left, "he");
        assert_eq!(right, "llo");
    }

    #[test]
    fn test_split_at_mid_odd() {
        let (left, right) = split_at_mid("world");
        assert_eq!(left, "wo");
        assert_eq!(right, "rld");
    }

    #[test]
    fn test_split_at_mid_unicode() {
        let (left, right) = split_at_mid("🚀rust");
        // Should split at char boundary, not byte boundary
        assert!(left.len() > 0);
        assert!(right.len() > 0);
    }

    #[test]
    fn test_split_at_mid_empty() {
        let (left, right) = split_at_mid("");
        assert_eq!(left, "");
        assert_eq!(right, "");
    }

    #[test]
    fn test_split_at_mid_single_char() {
        let (left, right) = split_at_mid("a");
        assert_eq!(left, "");
        assert_eq!(right, "a");
    }
}
