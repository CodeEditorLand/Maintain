//! # Build::Pipeline::Execution::Run_Stages_Deferred: Run an arbitrary stage
//! subset with checkpoint/resume and verification cache maintenance deferred to
//! the caller (Watch performs one combined invalidation/prune pass after its
//! scenario and test phases).

/// Run an arbitrary stage subset with checkpoint/resume and verification cache
/// maintenance deferred to the caller (Watch performs one combined
/// invalidation/prune pass after its scenario and test phases).
pub fn Fn(
	Root: &Path,

	Stages: &[Stage],
) -> Result<Report, String> {
	Run_Stages_Mode(Root, Stages, false, false)
}

use std::path::Path;

use crate::Build::Pipeline::{
	Execution::Run_Stages_Mode::Fn as Run_Stages_Mode,
	Report::Struct as Report,
	Stage::Enum as Stage,
};
