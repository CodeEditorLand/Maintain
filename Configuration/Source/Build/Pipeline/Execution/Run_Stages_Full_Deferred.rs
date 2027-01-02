//! # Build::Pipeline::Execution::Run_Stages_Full_Deferred: `Run_Stages_Full`
//! with verification cache maintenance deferred to the caller so a Watch cycle
//! never prunes twice.

/// `Run_Stages_Full` with verification cache maintenance deferred to the
/// caller so a Watch cycle never prunes twice.
pub fn Fn(
	Root: &Path,

	Stages: &[Stage],
) -> Result<Report, String> {
	Run_Stages_Mode(Root, Stages, true, false)
}

use std::path::Path;

use crate::Build::Pipeline::{
	Execution::Run_Stages_Mode::Fn as Run_Stages_Mode,
	Report::Struct as Report,
	Stage::Enum as Stage,
};
