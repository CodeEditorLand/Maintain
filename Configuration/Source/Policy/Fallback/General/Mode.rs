//! # Policy::Fallback::General::Mode: the default mode
//!
//! ## Contract
//!
//! - `Const`: `Mode::PolicyModeEnum::Defined`, the default for `mode`: the pass
//!   that runs when the file names no mode.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// The pass that runs when the file names no mode.
pub const Const: PolicyModeEnum = PolicyModeEnum::Defined;

use crate::Policy::Mode::PolicyModeEnum;
