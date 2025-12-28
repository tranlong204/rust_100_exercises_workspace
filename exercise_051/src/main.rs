// Exercise 051
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Build a `Vec<i32>` and compute sum using `.iter().sum()`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 051");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sum_with_iter() {
        let vec = vec![1, 2, 3, 4, 5];
        let sum: i32 = vec.iter().sum();
        assert_eq!(sum, 15);
    }
}
    }
}
