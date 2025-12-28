// Exercise 001
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Print “Hello, Rust!” and explain `fn main()`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 001");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hello_rust() {
        // Test that the function exists and can be called
        // The actual implementation should print "Hello, Rust!"
        metadata(); // This should compile and run
    }

    #[test]
    fn test_main_function_exists() {
        // Verify that main function exists (it's the entry point)
        // This test ensures the basic structure is in place
        assert!(true); // Placeholder - main() is tested by running the program
    }
}
