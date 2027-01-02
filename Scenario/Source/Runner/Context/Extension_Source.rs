//! # Scenario::Runner::Context::Extension_Source: the user extension directory the plan reads
//!
//! ## Contract
//!
//! - `Method`: The user extension directory the plan reads (`extension_source`
//!   override or `~/.fiddee/extensions`).
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Context`; the parent module owns the shared
//!   contract.

impl Struct {
	/// The user extension directory the plan reads.
	pub fn Extension_Source(&self) -> PathBuf {
		self.Overrides
			.get("extension_source")
			.map(PathBuf::from)
			.unwrap_or_else(|| {
				Hosted::Environment::Read::String("USERPROFILE")
					.or_else(|| Hosted::Environment::Typed::ReadHomeDirectory())
					.map(|Home| {
						Path::new(&Home).join(".fiddee").join("extensions")
					})
					.unwrap_or_else(|| {
						PathBuf::from(".fiddee").join("extensions")
					})
			})
	}
}

use std::path::{Path, PathBuf};

use super::Struct;
