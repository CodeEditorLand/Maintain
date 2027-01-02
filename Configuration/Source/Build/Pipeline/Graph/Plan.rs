//! # Build::Pipeline::Graph::Plan: The ordered selected stages of one CLI
//! surface.

/// The ordered selected stages of one CLI surface.
pub fn Fn(
	_Root: &Path,

	Selection_Kind: Selection,
) -> Result<Vec<Stage>, String> {
	Order_Stages(Selection_Kind.Stages())
}

use std::path::Path;

use crate::Build::Pipeline::{
	Graph::Order_Stages::Fn as Order_Stages,
	Selection::Enum as Selection,
	Stage::Enum as Stage,
};
