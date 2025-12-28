// Exercise 056
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Do the same word counter but avoid extra allocations (hint: store `&str` with lifetime OR use `Cow`).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 056");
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
