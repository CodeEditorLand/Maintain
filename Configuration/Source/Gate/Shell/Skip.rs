//! # Gate::Shell::Skip: Directory names the walk never descends into.
//!
//! ## Contract
//!
//! - `Const`: Directory names the walk never descends into.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Shell`; the parent module owns the shared contract.

/// Directory names the walk never descends into.
pub const Const:&[&str] = &["Target", "node_modules", ".git", "Dependency"];
