//! # Policy::Fallback::Scope::Root: the default scope roots
//!
//! ## Contract
//!
//! - `Const`: `[".", "Element"]`, the default for `scope.roots`: the
//!   directories a walk starts from.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// The directories a walk starts from.
pub const Const: [&str; 2] = [".", "Element"];
