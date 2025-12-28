// Exercise 096
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Use `RwLock` for read-heavy shared state and explain the model.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 096");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::sync::RwLock;

    #[test]
    fn test_rwlock() {
        let lock = RwLock::new(5);
        {
            let r1 = lock.read().unwrap();
            let r2 = lock.read().unwrap();
            assert_eq!(*r1, 5);
            assert_eq!(*r2, 5);
        }
        {
            let mut w = lock.write().unwrap();
            *w += 1;
        }
        assert_eq!(*lock.read().unwrap(), 6);
    }
}
    }
}
