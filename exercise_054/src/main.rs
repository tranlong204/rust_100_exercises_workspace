// Exercise 054
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Use `.into_iter()` vs `.iter()` vs `.iter_mut()` and show differences.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 054");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iter_variants() {
        let vec = vec![1, 2, 3];
        
        // iter() - borrows
        let sum: i32 = vec.iter().sum();
        assert_eq!(sum, 6);
        
        // iter_mut() - mutable borrow
        let mut vec2 = vec![1, 2, 3];
        for x in vec2.iter_mut() {
            *x += 1;
        }
        assert_eq!(vec2, vec![2, 3, 4]);
        
        // into_iter() - consumes
        let sum2: i32 = vec.into_iter().sum();
        assert_eq!(sum2, 6);
    }
}
    }
}
