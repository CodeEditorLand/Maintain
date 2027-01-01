//! # DeriveReverse::Reverse::Sender::Scan::Relative: The slash-normalised path relative to `Root`.
//!
//! ## Contract
//!
//! - `Fn`: The slash-normalised path relative to `Root`.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender::Scan`; the parent module owns
//!   the shared contract.

/// The slash-normalised path relative to `Root`.
pub fn Fn(Root: &Path, File: &Path) -> String {
	Hosted::Path::Relative_Or::Fn(Root, File)
}

use std::path::Path;
