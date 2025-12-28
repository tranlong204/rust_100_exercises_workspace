// Exercise 087
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Use `cargo test` with `-- --nocapture` and print debug output.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 087");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_debug_output() {
        let value = 42;
        eprintln!("Debug: value = {}", value);
        assert_eq!(value, 42);
    }
}
    }
}
