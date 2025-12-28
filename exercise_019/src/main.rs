// Exercise 019
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Implement `drop_demo()` showing when values are dropped.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 019");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Droppable {
        id: i32,
    }

    impl Drop for Droppable {
        fn drop(&mut self) {
            // This is called when the value is dropped
            // In a real scenario, this might free resources
        }
    }

    #[test]
    fn test_drop_at_scope_end() {
        let d = Droppable { id: 1 };
        // d will be dropped at the end of this scope
        assert_eq!(d.id, 1);
        // d is dropped here
    }

    #[test]
    fn test_drop_on_move() {
        let d1 = Droppable { id: 1 };
        {
            let d2 = d1; // d1 is moved to d2
            // d1 is dropped (moved), d2 will be dropped at end of scope
            assert_eq!(d2.id, 1);
        }
        // d2 is dropped here
    }

    #[test]
    fn test_drop_demo() {
        // Values are dropped in reverse order of creation
        let d1 = Droppable { id: 1 };
        let d2 = Droppable { id: 2 };
        let d3 = Droppable { id: 3 };
        // d3, d2, d1 will be dropped in that order
        assert_eq!(d1.id + d2.id + d3.id, 6);
    }
}
