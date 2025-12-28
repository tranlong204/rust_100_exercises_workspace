// Exercise 037
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Write `fn pick<'a, T>(items: &'a [T], idx: usize) -> Option<&'a T>`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 037");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todo_exercise_037() {
        // TODO: Replace with real tests once implemented.
        // Example pattern:
        // assert_eq!(your_fn(...), expected);
        todo!("write tests for exercise_037");
    }
}
