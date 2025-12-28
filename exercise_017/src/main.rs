// Exercise 017
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Write a function that consumes a `Vec<i32>` and returns the sum and the vector back.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 017");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sum_and_return(vec: Vec<i32>) -> (i32, Vec<i32>) {
        let sum: i32 = vec.iter().sum();
        (sum, vec) // Return both sum and the vector
    }

    #[test]
    fn test_sum_and_return() {
        let vec = vec![1, 2, 3, 4, 5];
        let (sum, returned_vec) = sum_and_return(vec);
        assert_eq!(sum, 15);
        assert_eq!(returned_vec, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_sum_and_return_empty() {
        let vec = Vec::new();
        let (sum, returned_vec) = sum_and_return(vec);
        assert_eq!(sum, 0);
        assert!(returned_vec.is_empty());
    }

    #[test]
    fn test_sum_and_return_negative() {
        let vec = vec![-1, -2, 3];
        let (sum, returned_vec) = sum_and_return(vec);
        assert_eq!(sum, 0);
        assert_eq!(returned_vec, vec![-1, -2, 3]);
    }
}
