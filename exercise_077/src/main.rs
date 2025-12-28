// Exercise 077
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Implement a trait with an associated type and use it (Iterator-like).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 077");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    trait IteratorLike {
        type Item;
        fn next(&mut self) -> Option<Self::Item>;
    }

    struct Counter {
        count: i32,
    }

    impl IteratorLike for Counter {
        type Item = i32;
        fn next(&mut self) -> Option<Self::Item> {
            self.count += 1;
            Some(self.count)
        }
    }

    #[test]
    fn test_associated_type() {
        let mut counter = Counter { count: 0 };
        assert_eq!(counter.next(), Some(1));
    }
}
    }
}
