// Exercise 024
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Implement `increment_all(nums: &mut [i32])`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 024");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn increment_all(nums: &mut [i32]) {
        for num in nums {
            *num += 1;
        }
    }

    #[test]
    fn test_increment_all() {
        let mut nums = vec![1, 2, 3, 4, 5];
        increment_all(&mut nums);
        assert_eq!(nums, vec![2, 3, 4, 5, 6]);
    }

    #[test]
    fn test_increment_all_empty() {
        let mut nums: Vec<i32> = vec![];
        increment_all(&mut nums);
        assert!(nums.is_empty());
    }

    #[test]
    fn test_increment_all_negative() {
        let mut nums = vec![-1, 0, 1];
        increment_all(&mut nums);
        assert_eq!(nums, vec![0, 1, 2]);
    }

    #[test]
    fn test_increment_all_slice() {
        let mut arr = [10, 20, 30];
        increment_all(&mut arr);
        assert_eq!(arr, [11, 21, 31]);
    }
}
