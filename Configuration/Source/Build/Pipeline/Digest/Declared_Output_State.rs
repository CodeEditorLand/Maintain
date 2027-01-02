//! # Build::Pipeline::Digest::Declared_Output_State: project the
//! declared-output state of one stage

pub(crate) fn Fn(Root: &Path, Outputs: &[&str]) -> String {
	let Rows = ::Generator::Provenance::Digest::Declared::Outputs::Fn(Root, Outputs);

	Hosted::Stage::Cache::Digest_Outputs(&Rows)
}

use std::path::Path;
