//! # Run::Setup::Profile::Resolve::Default: the default profile name
//!
//! ## Contract
//!
//! - `Fn() -> String`: return
//!   `Run::Values::Fallback::Switch::ProfileDefault::Const` (`"debug"`) as an
//!   owned `String`.
//! - `MUST` read the value from
//!   `Run::Values::Fallback::Switch::ProfileDefault::Const` instead of
//!   repeating the literal (mechanism: the imported `Const`).
//! - Refuses a second literal: no string literal appears in the file
//!   (mechanism: the only value is the imported `Const`).
//!
//! ## Limits
//!
//! - Does not check that the profile exists in the configuration.

/// The default profile name.
pub fn Fn() -> String { ProfileDefault.to_string() }

use crate::Run::Values::Fallback::Switch::ProfileDefault::Const as ProfileDefault;
