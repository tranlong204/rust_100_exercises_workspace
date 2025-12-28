// Exercise 085
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Use `#[should_panic]` for a deliberate panic case (and explain why rare).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 085");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "deliberate")]
    fn test_should_panic() {
        panic!("deliberate panic");
    }
}
    }
}
