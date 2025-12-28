// Exercise 063
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Implement `tail -n` for a file efficiently.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 063");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tail_n() {
        let lines = vec!["line1", "line2", "line3", "line4", "line5"];
        let n = 2;
        let tail: Vec<&str> = lines.iter().rev().take(n).rev().copied().collect();
        assert_eq!(tail, vec!["line4", "line5"]);
    }
}
    }
}
