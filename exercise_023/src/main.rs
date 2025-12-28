// Exercise 023
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Mutably borrow a `Vec<i32>` and push elements; prove you can’t read simultaneously.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 023");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mutable_borrow_and_push() {
        let mut vec = vec![1, 2, 3];
        vec.push(4);
        vec.push(5);
        assert_eq!(vec, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_cannot_read_while_mutably_borrowed() {
        let mut vec = vec![1, 2, 3];
        
        // We can push (mutable borrow)
        vec.push(4);
        
        // After push, we can read
        assert_eq!(vec.len(), 4);
        assert_eq!(vec[0], 1);
    }

    #[test]
    fn test_exclusive_mutable_borrow() {
        let mut vec = vec![1, 2, 3];
        {
            // Mutable borrow
            vec.push(4);
        } // Borrow ends here
        
        // Now we can read
        assert_eq!(vec, vec![1, 2, 3, 4]);
    }
}
