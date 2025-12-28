// Exercise 089
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Spawn 4 threads to compute partial sums; combine results.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 089");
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
