//! # Test: the crate's own suite, and the tree-shake check over built output
//!
//! ## What this is
//!
//! Two checks: the one wrapper around `cargo test` and `cargo check`, and the
//! forbidden-symbol scan over the release output already on disk.
//!
//! ## Why it exists
//!
//! A maintenance pass that changes a manifest or a source tree has one cheap
//! proof that it did not break the tree: the crate's own tests. A release
//! build has a second proof: that the telemetry symbols the tier removed are
//! actually gone from the bytes. Both are calls to something the tree already
//! uses - the toolchain, and the output of the build before this one - so the
//! family holds the two wrappers and no third mechanism.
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

pub mod Telemetry;
