//! # Build::Pipeline::Execution::Run_Stages: Run an arbitrary affected-stage
//! subset in DAG order with checkpoint/resume.

/// Run an arbitrary affected-stage subset in DAG order with checkpoint/resume.
pub fn Fn(Root: &Path, Stages: &[Stage]) -> Result<Report, String> {
	Run_Stages_Mode(Root, Stages, false, true)
}

use std::path::Path;

use crate::Build::Pipeline::{
	Execution::Run_Stages_Mode::Fn as Run_Stages_Mode,
	Report::Struct as Report,
	Stage::Enum as Stage,
};
