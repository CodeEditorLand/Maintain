//! # Policy::Fallback::Mode: the default mode
//!
//! ## Contract
//!
//! - `Const`: `Mode::Enum::Defined`, the default for `mode`: the pass that runs
//!   when the file names no mode.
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

use crate::Policy::Mode::Enum;

/// The pass that runs when the file names no mode.
pub const Const:Enum = Enum::Defined;
