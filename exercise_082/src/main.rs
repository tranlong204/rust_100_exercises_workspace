// Exercise 082
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Implement `std::error::Error` + `Display` for your error enum.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 082");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::fmt;

    struct MyType {
        value: i32,
    }

    impl fmt::Display for MyType {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            write!(f, "MyType({})", self.value)
        }
    }

    #[test]
    fn test_display() {
        let t = MyType { value: 42 };
        assert_eq!(format!("{}", t), "MyType(42)");
    }
}
    }
}
