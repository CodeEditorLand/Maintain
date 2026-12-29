//! # Gate::Shell::Scripts: Collect every `.sh` under the owned trees.
//!
//! ## Contract
//!
//! - `Fn`: Collect every `.sh` under the owned trees.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Shell`; the parent module owns the shared contract.

/// Collect every `.sh` under the owned trees.
pub fn Fn(LandRoot:&Path) -> Vec<std::path::PathBuf> {
	let mut Out = Vec::new();

	let Excluded =
		crate::Build::Resolution::WorkspaceTopology::Member::Exclude_List(LandRoot);

	for Root in ["Element", "Substrate"] {
		for File in Hosted::Walk::FilesAnySkipping::Fn(
			&LandRoot.join(Root),
			&["sh"],
			crate::Gate::Shell::Skip::Const,
		) {
			if crate::Build::Resolution::WorkspaceTopology::Member::Excludes_Path(
				LandRoot,
				&Excluded,
				&File,
			) {
				continue;
			}

			Out.push(File);
		}
	}

	Out.sort();

	Out
}

use std::path::Path;
