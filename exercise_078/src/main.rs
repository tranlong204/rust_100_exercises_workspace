// Exercise 078
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Write a tiny “plugin system” interface using traits + dynamic dispatch.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 078");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todo_exercise_078() {
        // TODO: Replace with real tests once implemented.
        // Example pattern:
        // assert_eq!(your_fn(...), expected);
        todo!("write tests for exercise_078");
    }
}
