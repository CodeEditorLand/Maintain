//! # Boundary::Elements::Generated_Root: generated tree audited for one Element
//!
//! ## Contract
//!
//! - `Fn(Entry, Name) -> PathBuf`: the generated tree audited for one Element.
//!
//! ## Limits
//!
//! - Mountain's Water tree is `Configuration/Generated/Water`; every other
//!   Element uses `Configuration/Generated`.

/// The generated tree audited for one Element.
///
/// Mountain's Water-owned generated tree lives at
/// `Configuration/Generated/Water`; Vine and Cocoon keep their own Water trees
/// at `Configuration/Generated`.
pub(in crate::Boundary) fn Fn(Entry:&Path, Name:&str) -> PathBuf {

	match Name {
		"Mountain" => Entry.join("Configuration/Generated/Water"),

		_ => Entry.join("Configuration/Generated"),
	}
}

use std::path::{Path, PathBuf};
