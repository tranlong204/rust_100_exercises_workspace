# Rust 100 Exercises (Rust-Native)

## Run an exercise
```bash
cargo run -p exercise_023
```

## Test an exercise
```bash
cargo test -p exercise_023
```

Difficulty tags are included as doc-comment markers (`#[easy]`, `#[medium]`, `#[hard]`)
so they are visible but do not require custom Rust macros.

## Scoreboard (auto-tracking)
Generate/update `SCOREBOARD.md`:
```bash
cargo run -p xtask -- gen-scoreboard
```

Completion detection rule:
- An exercise is **done** when `src/main.rs` no longer contains `TODO:` and no longer contains `todo!(`.
