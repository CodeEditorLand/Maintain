//! # Build::Pipeline::Graph::Visit_Stage: Depth-first dependency cycle check
//! over the semantic stage table.

/// Depth-first dependency cycle check over the semantic stage table.
pub(crate) fn Fn(
	Stage: Stage,

	Visiting: &mut Vec<Stage>,

	Done: &mut Vec<Stage>,
) -> Result<(), String> {
	if Done.contains(&Stage) {
		return Ok(());
	}

	if Visiting.contains(&Stage) {
		return Err(format!(
			"stage descriptors: dependency cycle at {}",
			Stage.ID()
		));
	}

	Visiting.push(Stage);

	for Dependency in Stage.Dependencies() {
		Fn(*Dependency, Visiting, Done)?;
	}

	Visiting.pop();

	Done.push(Stage);

	Ok(())
}

use crate::Build::Pipeline::{
	Stage::Enum as Stage,
};
