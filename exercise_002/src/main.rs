use std::io;
// Exercise 002
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// Read one line from stdin and trim newline safely.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 002");
    let mut input_line = String::new();
    io::stdin().read_line(&mut input_line).unwrap();
    let trimmed = input_line.trim();
    println!("Trimmed: {}", trimmed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_line_trim_newline() {
        // Test reading a line and trimming newline
        let input = "hello\n";
        let trimmed = input.trim_end_matches('\n');
        assert_eq!(trimmed, "hello");
        
        let input2 = "world\r\n";
        let trimmed2 = input2.trim_end_matches('\n').trim_end_matches('\r');
        assert_eq!(trimmed2, "world");
    }

    #[test]
    fn test_read_line_no_newline() {
        // Test that a line without newline works correctly
        let input = "no newline";
        let trimmed = input.trim_end_matches('\n');
        assert_eq!(trimmed, "no newline");
    }
}
