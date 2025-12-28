// Exercise 062
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Read a text file and stream lines using `BufRead::lines`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 062");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::io::{BufRead, BufReader, Cursor};

    #[test]
    fn test_bufread_lines() {
        let data = "line1
line2
line3";
        let reader = BufReader::new(Cursor::new(data));
        let lines: Vec<String> = reader.lines().collect::<Result<_, _>>().unwrap();
        assert_eq!(lines, vec!["line1", "line2", "line3"]);
    }
}
    }
}
