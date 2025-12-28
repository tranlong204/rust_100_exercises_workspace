// Exercise 068
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Define a trait `Summarize` and implement it for two structs.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 068");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    trait Summarize {
        fn summarize(&self) -> String;
    }

    struct Article {
        title: String,
    }

    impl Summarize for Article {
        fn summarize(&self) -> String {
            format!("Title: {}", self.title)
        }
    }

    #[test]
    fn test_trait() {
        let article = Article { title: "Rust".to_string() };
        assert_eq!(article.summarize(), "Title: Rust");
    }
}
    }
}
