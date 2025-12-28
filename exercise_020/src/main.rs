// Exercise 020
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Build a `String` incrementally without repeated allocations (hint: `with_capacity`).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 020");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_string_with_capacity() {
        let mut s = String::with_capacity(10);
        s.push_str("hello");
        s.push_str("world");
        assert_eq!(s, "helloworld");
        assert!(s.capacity() >= 10);
    }

    #[test]
    fn test_incremental_building() {
        let mut s = String::with_capacity(20);
        for i in 0..5 {
            s.push_str(&i.to_string());
        }
        assert_eq!(s, "01234");
    }

    #[test]
    fn test_with_capacity_vs_new() {
        let mut s1 = String::new();
        let mut s2 = String::with_capacity(100);
        
        // Both work, but s2 avoids reallocations
        s1.push_str("test");
        s2.push_str("test");
        
        assert_eq!(s1, s2);
        assert!(s2.capacity() >= 100);
    }
}
