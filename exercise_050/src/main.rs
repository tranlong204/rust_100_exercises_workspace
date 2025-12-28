// Exercise 050
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Implement `From` for your error type to enable `?` chaining.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 050");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::convert::From;

    #[derive(Debug)]
    struct MyError(String);

    impl From<std::num::ParseIntError> for MyError {
        fn from(err: std::num::ParseIntError) -> Self {
            MyError(format!("Parse error: {}", err))
        }
    }

    #[test]
    fn test_from_error() {
        let result: Result<i32, _> = "42".parse();
        assert!(result.is_ok());
    }
}
