// Exercise 029
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Write `count_bytes_vs_chars(s: &str)` and explain difference.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 029");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_bytes_vs_chars(s: &str) -> (usize, usize) {
        (s.len(), s.chars().count())
    }

    #[test]
    fn test_count_bytes_vs_chars() {
        assert_eq!(count_bytes_vs_chars("hello"), (5, 5));
        assert_eq!(count_bytes_vs_chars("🚀"), (4, 1)); // 4 bytes, 1 char
    }
}
    }
}
