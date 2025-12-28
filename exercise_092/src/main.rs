// Exercise 092
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Use channels (`std::sync::mpsc`) for producer-consumer.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 092");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::sync::mpsc;

    #[test]
    fn test_channel() {
        let (tx, rx) = mpsc::channel();
        tx.send(42).unwrap();
        assert_eq!(rx.recv().unwrap(), 42);
    }
}
    }
}
