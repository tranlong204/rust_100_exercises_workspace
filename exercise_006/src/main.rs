// Exercise 006
use difficulty_attr::{easy, medium, hard};

#[easy]
fn metadata() {}


//
// TODO:
// Use `match` on an enum `Direction { Up, Down, Left, Right }`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 006");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    enum Direction {
        Up,
        Down,
        Left,
        Right,
    }

    fn direction_to_string(dir: Direction) -> &'static str {
        match dir {
            Direction::Up => "up",
            Direction::Down => "down",
            Direction::Left => "left",
            Direction::Right => "right",
        }
    }

    #[test]
    fn test_match_up() {
        assert_eq!(direction_to_string(Direction::Up), "up");
    }

    #[test]
    fn test_match_down() {
        assert_eq!(direction_to_string(Direction::Down), "down");
    }

    #[test]
    fn test_match_left() {
        assert_eq!(direction_to_string(Direction::Left), "left");
    }

    #[test]
    fn test_match_right() {
        assert_eq!(direction_to_string(Direction::Right), "right");
    }

    #[test]
    fn test_match_all_variants() {
        let directions = vec![
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ];
        for dir in directions {
            match dir {
                Direction::Up | Direction::Down | Direction::Left | Direction::Right => {
                    assert!(true)
                }
            }
        }
    }
}
