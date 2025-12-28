// Exercise 009
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Use `if let` with `Option<i32>`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 009");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_if_let_some() {
        let opt: Option<i32> = Some(42);
        let mut found = false;
        if let Some(value) = opt {
            assert_eq!(value, 42);
            found = true;
        }
        assert!(found);
    }

    #[test]
    fn test_if_let_none() {
        let opt: Option<i32> = None;
        let mut found = false;
        if let Some(_) = opt {
            found = true;
        }
        assert!(!found);
    }

    #[test]
    fn test_if_let_with_value() {
        let opt: Option<i32> = Some(100);
        if let Some(x) = opt {
            assert_eq!(x, 100);
        } else {
            panic!("Expected Some value");
        }
    }
}
