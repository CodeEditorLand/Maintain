//! # Policy::Fallback::Manager: the default Python requirements manager
//!
//! ## Contract
//!
//! - `Const`: `"none"`, the default for `python.manager`; `none` means the
//!   Python pass is report-only.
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

/// The manager that owns Python requirements; `none` means report-only.
pub const Const:&str = "none";
