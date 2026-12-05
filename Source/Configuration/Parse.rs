
//! # Configuration::Parse: the two clap value parsers
//!
//! ## What this is
//!
//! The profile-name validator and the `KEY=VALUE` parser every command that
//! takes a profile or an environment override shares.
//!
//! ## Why it exists
//!
//! The build parser and the run parser take the same two value shapes. One
//! definition each means `--Profile` is validated the same way on every
//! command, and a change to the rule is a one-file change.
//!
//! ## What it refuses
//!
//! - A per-command copy: two validators would drift.
//! - A panicking parser: the answer is a `Result`, so clap prints it.
//! - A public surface: the parsers are crate-visible only.
//!
//! Schema index: `Parse` declares the shared value parsers.

pub mod KeyValue;
pub mod Profile;
