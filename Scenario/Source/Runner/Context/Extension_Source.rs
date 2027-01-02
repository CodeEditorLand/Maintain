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
				std::env::var("USERPROFILE")
					.or_else(|_| std::env::var("HOME"))
					.map(|Home| {
						Path::new(&Home).join(".fiddee").join("extensions")
					})
					.unwrap_or_else(|_| {
						PathBuf::from(".fiddee").join("extensions")
					})
			})
	}
}

use std::path::Path;
use std::path::PathBuf;

use super::Struct;
