//! The repository's documentation gates have no library.
//!
//! Their tests read `plan.md`, the READMEs, `test-data/golden` and the ratchet
//! baseline, and ask Cargo for the test list. They live in a crate of their own
//! so that a documentation edit is checked without building the conversion
//! stack: the CLI package's dev-dependencies include every parser, and a fresh
//! clone pays minutes for them before a single count is read.
//!
//! The gates are `tests/documentation_test.rs` (the counts the files decide) and
//! `tests/suite_facts_test.rs` (the counts only `cargo test -- --list` states).
