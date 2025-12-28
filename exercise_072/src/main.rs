// Exercise 072
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Implement `FromStr` for a custom type (parse from string).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 072");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::str::FromStr;

    struct Number {
        value: i32,
    }

    impl FromStr for Number {
        type Err = String;
        fn from_str(s: &str) -> Result<Self, Self::Err> {
            s.parse::<i32>()
                .map(|v| Number { value: v })
                .map_err(|e| format!("Parse error: {}", e))
        }
    }

    #[test]
    fn test_from_str() {
        assert_eq!(Number::from_str("42").unwrap().value, 42);
        assert!(Number::from_str("invalid").is_err());
    }
}
    }
}
