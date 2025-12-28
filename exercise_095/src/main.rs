// Exercise 095
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Build a concurrent word count across multiple files (threads + channels).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 095");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::thread;

    #[test]
    fn test_thread_spawn() {
        let handle = thread::spawn(|| {
            42
        });
        assert_eq!(handle.join().unwrap(), 42);
    }
}
    }
}
