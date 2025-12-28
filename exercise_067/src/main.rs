// Exercise 067
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Write `min_ref<T: Ord>(a: &T, b: &T) -> &T`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 067");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn min<T: Ord>(a: T, b: T) -> T {
        if a < b { a } else { b }
    }

    #[test]
    fn test_min_generic() {
        assert_eq!(min(1, 2), 1);
        assert_eq!(min('a', 'z'), 'a');
        assert_eq!(min("a", "z"), "a");
    }
}
    }
}
