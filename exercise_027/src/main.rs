// Exercise 027
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Show why returning `&str` from a function that creates a `String` fails (and fix design).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 027");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todo_exercise_027() {
        // TODO: Replace with real tests once implemented.
        // Example pattern:
        // assert_eq!(your_fn(...), expected);
        todo!("write tests for exercise_027");
    }
}
