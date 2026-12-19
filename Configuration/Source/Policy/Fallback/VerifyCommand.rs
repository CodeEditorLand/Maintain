//! # Policy::Fallback::VerifyCommand: the default resolution check
//!
//! ## Contract
//!
//! - `Const`: `"pnpm install --lockfile-only"`, the default for
//!   `verify.command`: the command that proves the graph still solves.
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

/// The command `Update::Verify` runs from the Land root to prove the graph
/// still solves.
pub const Const:&str = "pnpm install --lockfile-only";
