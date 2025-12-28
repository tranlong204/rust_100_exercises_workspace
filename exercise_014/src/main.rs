// Exercise 014
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Implement `take_and_return(s: String) -> String`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 014");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take_and_return(s: String) -> String {
        s // Return the moved String
    }

    #[test]
    fn test_take_and_return() {
        let s1 = String::from("hello");
        let s2 = take_and_return(s1);
        // s1 is moved, but s2 now owns the value
        assert_eq!(s2, "hello");
    }

    #[test]
    fn test_take_and_return_chain() {
        let s = String::from("test");
        let result = take_and_return(take_and_return(s));
        assert_eq!(result, "test");
    }

    #[test]
    fn test_take_and_return_modified() {
        fn take_and_modify(s: String) -> String {
            format!("{}!", s)
        }
        
        let s = String::from("hello");
        let result = take_and_modify(s);
        assert_eq!(result, "hello!");
    }
}
