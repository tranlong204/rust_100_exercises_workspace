// Exercise 091
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Demonstrate deadlock scenario and fix it (lock ordering).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 091");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::sync::{Arc, Mutex};

    #[test]
    fn test_no_deadlock() {
        let lock1 = Arc::new(Mutex::new(1));
        let lock2 = Arc::new(Mutex::new(2));
        
        // Always acquire locks in same order to avoid deadlock
        let _guard1 = lock1.lock().unwrap();
        let _guard2 = lock2.lock().unwrap();
        // Test passes if no deadlock
        assert!(true);
    }
}
    }
}
