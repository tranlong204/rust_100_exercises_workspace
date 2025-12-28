// Exercise 086
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Add doc tests (`///`) for one function.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 086");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Adds two numbers
    /// 
    /// # Examples
    /// ```
    /// assert_eq!(add(2, 3), 5);
    /// ```
    fn add(a: i32, b: i32) -> i32 {
        a + b
    }

    #[test]
    fn test_doc_test_example() {
        assert_eq!(add(2, 3), 5);
    }
}
    }
}
