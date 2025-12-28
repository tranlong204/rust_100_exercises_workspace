// Exercise 041
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Implement `enum Token { Number(i64), Plus, Minus, Star, Slash }`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 041");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    enum Token {
        Number(i64),
        Plus,
        Minus,
        Star,
        Slash,
    }

    #[test]
    fn test_token() {
        assert_eq!(Token::Number(42), Token::Number(42));
        assert_eq!(Token::Plus, Token::Plus);
    }
}
    }
}
