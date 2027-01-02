//! # Scenario::Runner::Context::Package_Directory: the packaged app directory the plan inspects
//!
//! ## Contract
//!
//! - `Method`: The packaged app directory the plan inspects
//!   (`package_directory` override or the built Bundled directory for the
//!   runtime host label).
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Context`; the parent module owns the shared
//!   contract.

impl Struct {
	/// The packaged app directory the plan inspects.
	pub fn Package_Directory(&self) -> PathBuf {
		self.Overrides
			.get("package_directory")
			.map(PathBuf::from)
			.unwrap_or_else(|| {
				self.Land_Root
					.join("built")
					.join(::Runtime::Host::Label::Fn())
					.join("Bundled")
					.join("Bundled")
					.join("debug-bundled")
			})
	}
}

use std::path::PathBuf;

use super::Struct;
