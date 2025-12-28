// Exercise 048
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Use `matches!` macro to simplify logic.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 048");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_matches_macro() {
        let opt = Some(42);
        assert!(matches!(opt, Some(_)));
        assert!(!matches!(opt, None));
    }
}
    }
}
