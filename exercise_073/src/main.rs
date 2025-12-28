// Exercise 073
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Implement `TryFrom<&str>` and return custom error.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 073");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::convert::TryFrom;

    struct Positive(i32);

    impl TryFrom<i32> for Positive {
        type Error = String;
        fn try_from(value: i32) -> Result<Self, Self::Error> {
            if value > 0 {
                Ok(Positive(value))
            } else {
                Err("Must be positive".to_string())
            }
        }
    }

    #[test]
    fn test_try_from() {
        assert!(Positive::try_from(42).is_ok());
        assert!(Positive::try_from(-1).is_err());
    }
}
    }
}
