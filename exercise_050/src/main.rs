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

    #[test]
    fn todo_exercise_050() {
        // TODO: Replace with real tests once implemented.
        // Example pattern:
        // assert_eq!(your_fn(...), expected);
        todo!("write tests for exercise_050");
    }
}
