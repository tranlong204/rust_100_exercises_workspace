// Exercise 084
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Write table-driven tests (multiple cases) cleanly.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 084");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_table_driven() {
        let test_cases = vec![
            ("hello", 5),
            ("world", 5),
            ("", 0),
        ];
        for (input, expected) in test_cases {
            assert_eq!(input.len(), expected);
        }
    }
}
    }
}
