//! # Build::Pipeline::Digest::Owner_Digest: digest the stage owner and Pipeline
//! source

pub(crate) fn Fn(Root: &Path, Node: Stage) -> String {
	let mut Declared: Vec<&str> = vec![
		"Element/Maintain/Configuration/Source/Build/Pipeline.rs",
		"Element/Maintain/Configuration/Source/Build/Pipeline",
	];

	Declared.extend_from_slice(Node.Owner_Inputs());

	::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(Root, &Declared)
}

use std::path::Path;

use crate::Build::Pipeline::{
	Stage::Enum as Stage,
};
