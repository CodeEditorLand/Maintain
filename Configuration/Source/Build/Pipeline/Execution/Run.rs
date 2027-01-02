//! # Build::Pipeline::Execution::Run: Run one CLI surface with the real stage
//! bodies and semantic checkpoints.

/// Run one CLI surface with the real stage bodies and semantic checkpoints.
pub fn Fn(Root: &Path, Selection_Kind: Selection) -> Result<Report, String> {
	Run_Mode(Root, Selection_Kind, false)
}

use std::path::Path;

use crate::Build::Pipeline::{
	Execution::Run_Mode::Fn as Run_Mode,
	Report::Struct as Report,
	Selection::Enum as Selection,
};
