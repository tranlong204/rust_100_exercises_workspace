// Exercise 046
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Implement `enum ApiError` and use a `thiserror`-style pattern (without crates).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 046");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todo_exercise_046() {
        // TODO: Replace with real tests once implemented.
        // Example pattern:
        // assert_eq!(your_fn(...), expected);
        todo!("write tests for exercise_046");
    }
}
