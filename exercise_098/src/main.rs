// Exercise 098
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Write an async-style state machine without async (manual poll concept).
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 098");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    enum State {
        Idle,
        Running,
        Finished,
    }

    #[test]
    fn test_state_machine() {
        let mut state = State::Idle;
        state = State::Running;
        assert_eq!(state, State::Running);
        state = State::Finished;
        assert_eq!(state, State::Finished);
    }
}
    }
}
