// Exercise 005
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Demonstrate mutability: `let x` vs `let mut x`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 005");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_immutable_variable() {
        let x = 5;
        // x = 6; // This would fail to compile - x is immutable
        assert_eq!(x, 5);
    }

    #[test]
    fn test_mutable_variable() {
        let mut x = 5;
        x = 6; // This works because x is mutable
        assert_eq!(x, 6);
        
        x += 1;
        assert_eq!(x, 7);
    }

    #[test]
    fn test_mutability_difference() {
        let immutable = 10;
        let mut mutable = 10;
        
        // immutable += 1; // Would fail
        mutable += 1;
        
        assert_eq!(immutable, 10);
        assert_eq!(mutable, 11);
    }
}
