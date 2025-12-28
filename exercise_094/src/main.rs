// Exercise 094
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Implement a simple rate limiter using `Instant` + shared state.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 094");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::time::Instant;

    #[test]
    fn test_rate_limiter() {
        let start = Instant::now();
        // Simulate rate limiting check
        let elapsed = start.elapsed();
        assert!(elapsed.as_secs() < 1);
    }
}
    }
}
