//! # Build::Pipeline::Execution::Run_With: Execute one selection with an
//! explicit digest function and stage-body seam.

/// Execute one selection with an explicit digest function and stage-body seam.
pub fn Fn<D, F>(
	Root: &Path,

	Selection_Kind: Selection,

	Digests: D,

	Execute: F,
) -> Result<Report, String>
where
	D: Fn(&Path, Stage) -> Option<crate::Regenerate::Checkpoint::Digests>,
	F: FnMut(Stage, &Path) -> Result<Stage_Result, String>, {
	let Ordered = Plan(Root, Selection_Kind)?;

	Run_Plan(Root, Ordered, Some(Selection_Kind), Digests, Execute, false)
}

use std::path::Path;

use crate::Build::Pipeline::{
	Execution::Run_Plan::Fn as Run_Plan,
	Graph::Plan::Fn as Plan,
	Report::Struct as Report,
	Selection::Enum as Selection,
	Stage::Enum as Stage,
	Stage_Result::Struct as Stage_Result,
};
