// Exercise 053
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Filter even numbers into a new Vec using `.filter().collect()`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 053");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_even() {
        let nums = vec![1, 2, 3, 4, 5, 6];
        let evens: Vec<i32> = nums.iter().filter(|&&n| n % 2 == 0).copied().collect();
        assert_eq!(evens, vec![2, 4, 6]);
    }
}
    }
}
