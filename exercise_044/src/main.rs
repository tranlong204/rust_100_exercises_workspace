// Exercise 044
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Implement `Option`/`Result` conversions: `ok_or`, `map`, `and_then`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 044");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_option_result_conversions() {
        let opt = Some(42);
        let result: Result<i32, &str> = opt.ok_or("error");
        assert_eq!(result, Ok(42));
        
        let mapped = opt.map(|x| x * 2);
        assert_eq!(mapped, Some(84));
        
        let and_then = opt.and_then(|x| if x > 0 { Some(x * 2) } else { None });
        assert_eq!(and_then, Some(84));
    }
}
    }
}
