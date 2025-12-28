// Exercise 015
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Explain and demo `Copy` types vs non-`Copy`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 015");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_copy_types() {
        // i32 is Copy - values are copied, not moved
        let x = 5;
        let y = x; // x is copied to y
        assert_eq!(x, 5); // x is still valid
        assert_eq!(y, 5);
        
        let z = x; // x can be used again
        assert_eq!(z, 5);
    }

    #[test]
    fn test_non_copy_types() {
        // String is not Copy - values are moved
        let s1 = String::from("hello");
        let s2 = s1; // s1 is moved to s2
        // s1 is no longer valid
        assert_eq!(s2, "hello");
    }

    #[test]
    fn test_copy_vs_move() {
        // Copy types: i32, bool, char, f64, etc.
        let a = 10;
        let b = a;
        let c = a; // Can use a multiple times
        assert_eq!(a + b + c, 30);
        
        // Non-Copy types: String, Vec, etc.
        let vec1 = vec![1, 2, 3];
        let vec2 = vec1; // vec1 is moved
        // vec1 is no longer valid
        assert_eq!(vec2, vec![1, 2, 3]);
    }
}
