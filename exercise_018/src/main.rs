// Exercise 018
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Avoid cloning: build a `Vec<String>` and print lengths via borrowing.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 018");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_borrow_lengths_without_cloning() {
        let strings = vec![
            String::from("hello"),
            String::from("world"),
            String::from("rust"),
        ];
        
        // Borrow to get lengths without cloning
        let lengths: Vec<usize> = strings.iter().map(|s| s.len()).collect();
        
        // strings is still valid
        assert_eq!(lengths, vec![5, 5, 4]);
        assert_eq!(strings[0], "hello");
        assert_eq!(strings[1], "world");
        assert_eq!(strings[2], "rust");
    }

    #[test]
    fn test_print_lengths_via_borrowing() {
        let strings = vec![
            String::from("a"),
            String::from("ab"),
            String::from("abc"),
        ];
        
        let lengths: Vec<usize> = strings.iter().map(|s| s.len()).collect();
        assert_eq!(lengths, vec![1, 2, 3]);
        // Original strings are still owned
        assert_eq!(strings.len(), 3);
    }
}
