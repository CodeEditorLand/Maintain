//! # Build::Pipeline::Execution::Run_Full: Run one CLI surface with every
//! checkpoint cache bypassed (neither probed nor recorded); the full stage set
//! always runs and never narrows.

/// Run one CLI surface with every checkpoint cache bypassed (neither probed
/// nor recorded); the full stage set always runs and never narrows.
pub fn Fn(
	Root: &Path,

	Selection_Kind: Selection,
) -> Result<Report, String> {
	Run_Mode(Root, Selection_Kind, true)
}

use std::path::Path;

use crate::Build::Pipeline::{
	Execution::Run_Mode::Fn as Run_Mode,
	Report::Struct as Report,
	Selection::Enum as Selection,
};
