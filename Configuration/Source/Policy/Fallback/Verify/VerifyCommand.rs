//! # Policy::Fallback::Verify::VerifyCommand: the default resolution check
//!
//! ## Contract
//!
//! - `Const`: `"pnpm install --lockfile-only"`, the default for
//!   `verify.command`: the command that proves the graph still solves.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// The command `Update::Inventory::Verify::Fn` runs from the Land root to prove
/// the graph still solves.
pub const Const: &str = "pnpm install --lockfile-only";
