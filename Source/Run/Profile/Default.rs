
//! # Run::Profile::Default: the default profile name
//!
//! ## What this is
//!
//! The one spelling of the profile a run resolves when none is named.
//!
//! ## What it refuses
//!
//! - A second literal: the value lives in `Fallback`.

use crate::Run::Fallback::ProfileDefault::Const as ProfileDefault;

/// The default profile name.
pub fn Fn() -> String {
	ProfileDefault.to_string()
}
