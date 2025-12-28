// Exercise 047
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Demonstrate exhaustive matching and why it matters.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 047");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    enum Color {
        Red,
        Green,
        Blue,
    }

    #[test]
    fn test_exhaustive_match() {
        let color = Color::Red;
        match color {
            Color::Red | Color::Green | Color::Blue => {
                assert!(true);
            }
        }
    }
}
    }
}
