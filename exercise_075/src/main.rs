// Exercise 075
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Implement `AsRef<str>` for a struct holding a string.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 075");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::convert::AsRef;

    struct Wrapper {
        s: String,
    }

    impl AsRef<str> for Wrapper {
        fn as_ref(&self) -> &str {
            &self.s
        }
    }

    #[test]
    fn test_as_ref() {
        let w = Wrapper { s: "test".to_string() };
        assert_eq!(w.as_ref(), "test");
    }
}
    }
}
