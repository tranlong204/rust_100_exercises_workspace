// Exercise 016
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Create a struct `User { name: String }` and move it into a vector.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 016");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    struct User {
        name: String,
    }

    #[test]
    fn test_move_user_into_vector() {
        let user = User {
            name: String::from("Alice"),
        };
        let mut users = Vec::new();
        users.push(user); // user is moved into vector
        // user is no longer valid
        assert_eq!(users.len(), 1);
        assert_eq!(users[0].name, "Alice");
    }

    #[test]
    fn test_multiple_users() {
        let users = vec![
            User { name: String::from("Alice") },
            User { name: String::from("Bob") },
            User { name: String::from("Charlie") },
        ];
        assert_eq!(users.len(), 3);
        assert_eq!(users[0].name, "Alice");
    }
}
