// Exercise 061
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Implement a simple LRU-ish cache using `VecDeque` + `HashMap`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 061");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::{VecDeque, HashMap};

    #[test]
    fn test_lru_cache() {
        let mut cache: VecDeque<String> = VecDeque::new();
        cache.push_back("item1".to_string());
        cache.push_back("item2".to_string());
        assert_eq!(cache.len(), 2);
    }
}
    }
}
