// Exercise 055
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Implement a word frequency counter with `HashMap<String, usize>`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 055");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::HashMap;

    #[test]
    fn test_word_frequency() {
        let mut map = HashMap::new();
        *map.entry("hello".to_string()).or_insert(0) += 1;
        *map.entry("world".to_string()).or_insert(0) += 1;
        *map.entry("hello".to_string()).or_insert(0) += 1;
        assert_eq!(map.get("hello"), Some(&2));
        assert_eq!(map.get("world"), Some(&1));
    }
}
    }
}
