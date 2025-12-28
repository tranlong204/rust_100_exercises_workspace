// Exercise 099
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// If using Tokio: write an async TCP echo server (or outline in std if not).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 099");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_async_concept() {
        // Manual state machine for async-like behavior
        enum AsyncState {
            Pending,
            Ready,
        }
        let state = AsyncState::Pending;
        match state {
            AsyncState::Pending | AsyncState::Ready => assert!(true),
        }
    }
}
    }
}
