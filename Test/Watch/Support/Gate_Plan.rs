//! # Test::Watch::Support::Gate_Plan: build the watch plan for a changed Gate.rs path.

/// Build the watch plan for a changed Gate.rs path.
pub(crate) fn Fn(Root: &Path) -> LibraryMaintain::Build::Watch::Plan::Struct {
	Map(
		Root,
		&Batch::From_Paths(
			Root,
			&[String::from("Element/Maintain/Configuration/Source/Gate.rs")],
		),
	)
	.expect("gate plan")
}

use std::path::Path;

use LibraryMaintain::Build::Watch::{Batch::Struct as Batch, Map::Fn as Map};
