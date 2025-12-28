// Exercise 013
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Write `len(s: String) -> usize` then rewrite it to accept `&str`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 013");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn len_string(s: String) -> usize {
        s.len()
    }

    fn len_str(s: &str) -> usize {
        s.len()
    }

    #[test]
    fn test_len_string() {
        let s = String::from("hello");
        assert_eq!(len_string(s), 5);
        // s is moved, can't use it here
    }

    #[test]
    fn test_len_str() {
        let s = String::from("world");
        assert_eq!(len_str(&s), 5);
        // s is still valid because we borrowed
        assert_eq!(s, "world");
    }

    #[test]
    fn test_len_str_with_string_literal() {
        assert_eq!(len_str("test"), 4);
    }

    #[test]
    fn test_len_str_borrowing() {
        let s1 = String::from("hello");
        let s2 = "world";
        assert_eq!(len_str(&s1), 5);
        assert_eq!(len_str(s2), 5);
    }
}
