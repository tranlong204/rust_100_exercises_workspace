// Exercise 100
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Build a mini “task runner”: parse CLI args -> dispatch commands -> report errors cleanly.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 100");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_runner_concept() {
        let args: Vec<String> = std::env::args().collect();
        // Test that we can parse args
        assert!(!args.is_empty());
    }
}
