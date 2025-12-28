// Exercise 078
use difficulty_attr::{easy, medium, hard};

#[hard]
fn metadata() {}


//
// TODO:
// Write a tiny “plugin system” interface using traits + dynamic dispatch.
//
// Notes:
// - Prefer returning Result/Option over panicking.
// - Add tests in the `tests` module below.

fn main() {
    println!("Exercise 078");
    // TODO: Call your implementation here.
}

#[cfg(test)]
mod tests {
    use super::*;

    trait Plugin {
        fn execute(&self) -> String;
    }

    struct MyPlugin;

    impl Plugin for MyPlugin {
        fn execute(&self) -> String {
            "result".to_string()
        }
    }

    #[test]
    fn test_plugin() {
        let plugin: Box<dyn Plugin> = Box::new(MyPlugin);
        assert_eq!(plugin.execute(), "result");
    }
}
    }
}
