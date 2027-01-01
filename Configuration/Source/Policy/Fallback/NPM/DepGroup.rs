//! # Policy::Fallback::NPM::DepGroup: the default `package.json` blocks
//!
//! ## Contract
//!
//! - `Const`: `["prod", "dev", "optional", "peer", "bundle"]`, the default for
//!   `npm.depGroups`: the dependency blocks of a `package.json` a pass visits.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// The dependency blocks of a `package.json` a pass visits.
pub const Const: [&str; 5] = ["prod", "dev", "optional", "peer", "bundle"];
