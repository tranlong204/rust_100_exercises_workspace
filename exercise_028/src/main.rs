// Exercise 028
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Implement `find_max(nums: &[i32]) -> Option<i32>` without copying large data.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 028");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_max(nums: &[i32]) -> Option<i32> {
        nums.iter().max().copied()
    }

    #[test]
    fn test_find_max() {
        assert_eq!(find_max(&[1, 5, 3, 2]), Some(5));
        assert_eq!(find_max(&[]), None);
        assert_eq!(find_max(&[-1, -5, -3]), Some(-1));
    }
}
    }
}
