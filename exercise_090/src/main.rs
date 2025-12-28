// Exercise 090
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Use `Arc<Mutex<Vec<i32>>>` to share and mutate safely.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 090");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::sync::{Arc, Mutex};

    #[test]
    fn test_arc_mutex() {
        let data = Arc::new(Mutex::new(0));
        let data_clone = Arc::clone(&data);
        *data_clone.lock().unwrap() = 42;
        assert_eq!(*data.lock().unwrap(), 42);
    }
}
    }
}
