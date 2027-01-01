//! # Policy::Fallback::General::Manager: the default Python requirements manager
//!
//! ## Contract
//!
//! - `Const`: `"none"`, the default for `python.manager`; `none` means the
//!   Python pass is report-only.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// The manager that owns Python requirements; `none` means report-only.
pub const Const: &str = "none";
