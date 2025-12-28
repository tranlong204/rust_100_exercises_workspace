// Exercise 052
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Re-implement sum using `.fold()` and explain ownership.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 052");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fold() {
        let vec = vec![1, 2, 3, 4, 5];
        let sum = vec.iter().fold(0, |acc, x| acc + x);
        assert_eq!(sum, 15);
    }
}
    }
}
