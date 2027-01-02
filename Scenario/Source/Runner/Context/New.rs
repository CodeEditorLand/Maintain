//! # Scenario::Runner::Context::New: build a context for the Land root and the given overrides
//!
//! ## Contract
//!
//! - `Method`: Builds a context for `Land_Root` and the given overrides;
//!   `<Land_Root>/Target/scenario` is the neutral run root unless `run_root`
//!   overrides it.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Context`; the parent module owns the shared
//!   contract.

impl Struct {
	/// Builds a context for `Land_Root` and the given overrides.
	pub fn New(
		Land_Root: &Path,

		DryRun: bool,

		Overrides: BBTreeMap<String, String>,
	) -> Self {
		let Run_Root = Overrides
			.get("run_root")
			.map(PathBuf::from)
			.unwrap_or_else(|| Land_Root.join("Target").join("scenario"));

		Self { Land_Root: Land_Root.to_path_buf(), Run_Root, DryRun, Overrides }
	}
}

use std::path::Path;
use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use super::Struct;
