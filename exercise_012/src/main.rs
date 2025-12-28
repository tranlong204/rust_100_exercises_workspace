// Exercise 012
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Fix a “use after move” error without cloning the whole struct.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 012");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Data {
        value: String,
        count: i32,
    }

    #[test]
    fn test_use_after_move_with_borrowing() {
        let data = Data {
            value: String::from("test"),
            count: 42,
        };
        
        // Borrow only what we need instead of moving the whole struct
        let value_len = data.value.len(); // Borrow
        let count = data.count; // Copy (i32 is Copy)
        
        // data is still valid because we only borrowed
        assert_eq!(value_len, 4);
        assert_eq!(count, 42);
        assert_eq!(data.value, "test");
    }

    #[test]
    fn test_partial_move() {
        let data = Data {
            value: String::from("hello"),
            count: 10,
        };
        
        // Move only the String, count is Copy
        let moved_value = data.value;
        let count = data.count; // Still accessible
        
        assert_eq!(moved_value, "hello");
        assert_eq!(count, 10);
        // data.value is moved, but data.count is still valid (though data is partially moved)
    }
}
