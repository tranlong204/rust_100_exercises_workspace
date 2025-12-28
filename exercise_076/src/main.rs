// Exercise 076
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Write a generic `Map<K, V>` wrapper around `HashMap` with typed methods.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 076");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::HashMap;

    struct Map<K, V> {
        inner: HashMap<K, V>,
    }

    impl<K, V> Map<K, V> {
        fn new() -> Self {
            Map { inner: HashMap::new() }
        }
    }

    #[test]
    fn test_map_wrapper() {
        let map: Map<String, i32> = Map::new();
        // Test that it compiles
        assert!(true);
    }
}
    }
}
