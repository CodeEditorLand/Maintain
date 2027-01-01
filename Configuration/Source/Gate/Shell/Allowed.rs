//! # Gate::Shell::Allowed: The only shell script filenames the tree allows.
//!
//! ## Contract
//!
//! - `Const`: The only shell script filenames the tree allows.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Shell`; the parent module owns the shared contract.

/// The only shell script filenames the tree allows.
pub const Const: &[&str] = &["Run.sh", "prepublishOnly.sh"];
