// Exercise 065
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Write an iterator adapter yourself: `struct EveryNth<I> { ... }` implementing `Iterator`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 065");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    struct EveryNth<I> {
        iter: I,
        n: usize,
        count: usize,
    }

    impl<I: Iterator> Iterator for EveryNth<I> {
        type Item = I::Item;
        fn next(&mut self) -> Option<Self::Item> {
            loop {
                let item = self.iter.next()?;
                if self.count % self.n == 0 {
                    self.count += 1;
                    return Some(item);
                }
                self.count += 1;
            }
        }
    }

    #[test]
    fn test_every_nth() {
        let vec = vec![1, 2, 3, 4, 5, 6];
        let mut iter = EveryNth { iter: vec.into_iter(), n: 2, count: 0 };
        assert_eq!(iter.next(), Some(1));
        assert_eq!(iter.next(), Some(3));
    }
}
    }
}
