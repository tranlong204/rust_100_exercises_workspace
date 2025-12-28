// Exercise 030
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Implement `concat_slices(a: &[u8], b: &[u8]) -> Vec<u8>`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 030");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    fn concat_slices(a: &[u8], b: &[u8]) -> Vec<u8> {
        let mut result = Vec::with_capacity(a.len() + b.len());
        result.extend_from_slice(a);
        result.extend_from_slice(b);
        result
    }

    #[test]
    fn test_concat_slices() {
        assert_eq!(concat_slices(&[1, 2], &[3, 4]), vec![1, 2, 3, 4]);
        assert_eq!(concat_slices(&[], &[1]), vec![1]);
    }
}
