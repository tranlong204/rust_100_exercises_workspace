// Exercise 064
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Implement `uniq` that collapses consecutive duplicates (like Unix `uniq`).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 064");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uniq() {
        let vec = vec![1, 1, 2, 2, 2, 3, 3];
        let uniq: Vec<i32> = vec.iter()
            .fold(Vec::new(), |mut acc, &x| {
                if acc.last() != Some(&x) {
                    acc.push(x);
                }
                acc
            });
        assert_eq!(uniq, vec![1, 2, 3]);
    }
}
    }
}
