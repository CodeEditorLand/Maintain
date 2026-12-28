//! # Derive::Reverse::Sender::Scan::Relative: The slash-normalised path relative to `Root`.
//!
//! ## Contract
//!
//! - `Fn`: The slash-normalised path relative to `Root`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Sender::Scan`; the parent module owns the
//!   shared contract.

/// The slash-normalised path relative to `Root`.
pub(crate) fn Fn(Root:&Path, File:&Path) -> String {

	match File.strip_prefix(Root) {
		Ok(Each) => {
			Each.components()
				.map(|One| One.as_os_str().to_string_lossy().to_string())
				.collect::<Vec<_>>()
				.join("/")
		},

		Err(_) => Hosted::Path::Slash::Fn(&File.to_string_lossy()),
	}
}

use std::path::Path;
