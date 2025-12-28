// Exercise 040
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Write a small example using `Cow<'a, str>` to avoid unnecessary allocation.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 040");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::borrow::Cow;

    #[test]
    fn test_cow() {
        let s = "hello";
        let cow: Cow<str> = Cow::Borrowed(s);
        assert_eq!(cow, "hello");
        
        let owned: Cow<str> = Cow::Owned(String::from("world"));
        assert_eq!(owned, "world");
    }
}
    }
}
