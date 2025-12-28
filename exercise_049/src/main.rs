// Exercise 049
use difficulty_attr::{easy, medium, hard};

#[medium]
fn metadata() {}


//
// TODO:
// Write a state machine as an enum: `Idle -> Running -> Finished`.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 049");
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
