//! # Build::Pipeline::Execution::Run_Stages_Full_With: Execute an arbitrary
//! stage subset with an explicit digest function and body seam, bypassing every
//! checkpoint probe and record.

/// Execute an arbitrary stage subset with an explicit digest function and body
/// seam, bypassing every checkpoint probe and record.
pub fn Fn<D, F>(
	Root: &Path,

	Stages: &[Stage],

	Digests: D,

	Execute: F,
) -> Result<Report, String>
where
	D: Fn(&Path, Stage) -> Option<crate::Regenerate::Checkpoint::Digests>,
	F: FnMut(Stage, &Path) -> Result<Stage_Result, String>, {
	let Ordered = Order_Stages(Stages)?;

	Run_Plan(Root, Ordered, None, Digests, Execute, true)
}

use std::path::Path;

use crate::Build::Pipeline::{
	Execution::Run_Plan::Fn as Run_Plan,
	Graph::Order_Stages::Fn as Order_Stages,
	Report::Struct as Report,
	Stage::Enum as Stage,
	Stage_Result::Struct as Stage_Result,
};
