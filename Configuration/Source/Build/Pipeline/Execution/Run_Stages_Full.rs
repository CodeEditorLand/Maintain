//! # Build::Pipeline::Execution::Run_Stages_Full: Run an arbitrary stage subset
//! with every checkpoint cache bypassed.

/// Run an arbitrary stage subset with every checkpoint cache bypassed.
pub fn Fn(
	Root: &Path,

	Stages: &[Stage],
) -> Result<Report, String> {
	Run_Stages_Mode(Root, Stages, true, true)
}

use std::path::Path;

use crate::Build::Pipeline::{
	Execution::Run_Stages_Mode::Fn as Run_Stages_Mode,
	Report::Struct as Report,
	Stage::Enum as Stage,
};
