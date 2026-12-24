//! # Gate::Shell::Scripts: Collect every `.sh` under the owned trees.
//!
//! ## Contract
//!
//! - `Fn`: Collect every `.sh` under the owned trees.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Shell`; the parent module owns the shared contract.

use std::path::Path;

/// Collect every `.sh` under the owned trees.
pub fn Fn(LandRoot:&Path) -> Vec<std::path::PathBuf> {
	let mut Out = Vec::new();

	for Root in ["Element", "Substrate"] {
		Out.extend(Hosted::Walk::FilesAnySkipping::Fn(
			&LandRoot.join(Root),
			&["sh"],
			crate::Gate::Shell::Skip::Const,
		));
	}

	Out.sort();

	Out
}
