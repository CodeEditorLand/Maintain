//! # Test: run the crate's own test suite through cargo
//!
//! ## What this is
//!
//! The one wrapper around `cargo test` and `cargo check`: build the command
//! line, send it through the process seam, and report what it said.
//!
//! ## Why it exists
//!
//! A maintenance pass that changes a manifest or a source tree has one cheap
//! proof that it did not break the tree: the crate's own tests. Running them
//! is not a maintenance verb of its own - it is a call to the toolchain the
//! tree already uses - so the family exists to hold the one wrapper and the
//! one command line it builds.
//!
//! ## What it refuses
//!
//! - A second spawn site: the command goes through the process seam.
//! - A hidden suite: the command is the crate's own `cargo test` or `cargo
//!   check`, never a list of tests this crate maintains.
//! - A silent pass: a non-zero exit is reported and the verb fails.
//!
//! Schema index: this file declares its children and holds no definition.

pub mod Run;
