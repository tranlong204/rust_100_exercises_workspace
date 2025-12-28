// Exercise 011
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Show move semantics with `String` (move into a function).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 011");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take_ownership(s: String) -> usize {
        s.len() // s is moved here
    }

    #[test]
    fn test_move_string_into_function() {
        let s = String::from("hello");
        let len = take_ownership(s);
        // s is no longer valid here - it was moved
        assert_eq!(len, 5);
    }

    #[test]
    fn test_move_semantics() {
        let s1 = String::from("test");
        let s2 = s1; // s1 is moved to s2
        // s1 is no longer valid
        assert_eq!(s2, "test");
    }
}
