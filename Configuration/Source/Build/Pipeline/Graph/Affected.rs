//! # Build::Pipeline::Graph::Affected: Stages affected by the changed
//! root-relative paths: changed producers plus transitive dependents, in DAG
//! order.

/// Stages affected by the changed root-relative paths: changed producers plus
/// transitive dependents, in DAG order.
pub fn Fn(
	_Root: &Path,

	Changed: &[String],
) -> Result<Vec<Stage>, String> {
	let mut Hit: Vec<Stage> = Vec::new();

	for Raw in Changed {
		let Path = Normalize_Path(Raw);

		if Path.is_empty() {
			continue;
		}

		for Node in All_Stages {
			let Matched = Node
				.Inputs()
				.iter()
				.chain(Node.Outputs().iter())
				.any(|Selector| Selector_Matches(Selector, &Path));

			if Matched && !Hit.contains(Node) {
				Hit.push(*Node);
			}
		}
	}

	loop {
		let mut Added = false;

		for Node in All_Stages {
			if Hit.contains(Node) {
				continue;
			}

			if Node.Dependencies().iter().any(|Dep| Hit.contains(Dep)) {
				Hit.push(*Node);

				Added = true;
			}
		}

		if !Added {
			break;
		}
	}

	Order_Stages(&Hit)
}

use std::path::Path;

use crate::Build::Pipeline::{
	Digest::{
		Normalize_Path::Fn as Normalize_Path,
		Selector_Matches::Fn as Selector_Matches,
	},
	Graph::Order_Stages::Fn as Order_Stages,
	Stage::{
		All_Stages::Const as All_Stages,
		Enum as Stage,
	},
};
