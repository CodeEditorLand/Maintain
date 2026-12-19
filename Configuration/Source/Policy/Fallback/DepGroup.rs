//! # Policy::Fallback::DepGroup: the default `package.json` blocks
//!
//! ## Contract
//!
//! - `Const`: `["prod", "dev", "optional", "peer", "bundle"]`, the default for
//!   `npm.depGroups`: the dependency blocks of a `package.json` a pass visits.
//! - `MUST` be the one default for that key: `Policy::Load::Base` reads it when
//!   `Policy.json` omits the key.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: `Policy.json` is allowed to be partial, so an omitted key must
//! still resolve to the value Land has always used.

/// The dependency blocks of a `package.json` a pass visits.
pub const Const:[&str; 5] = ["prod", "dev", "optional", "peer", "bundle"];
