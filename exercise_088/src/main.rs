// Exercise 088
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Add property-ish tests manually: random inputs, verify invariants (no external crates).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 088");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_property_style() {
        // Test invariant: sum of positive numbers is positive
        let nums = vec![1, 2, 3, 4, 5];
        let sum: i32 = nums.iter().sum();
        assert!(sum > 0);
    }
}
    }
}
