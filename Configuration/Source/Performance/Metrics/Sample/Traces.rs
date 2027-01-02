//! # Performance::Metrics::Sample::Traces: stage trace JSONL loading and trace samples
//!
//! ## Contract
//!
//! - `Load(Paths) -> Result<Vec<Hosted::Stage::Record>, String>`: read existing
//!   stage trace JSONL files through `Hosted::Stage::Read_Trace`.
//! - `From_Traces(Paths) -> Result<Sample::Input::Struct, String>`: build a
//!   sample from existing stage trace JSONL files.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Read existing stage trace JSONL files through `Hosted::Stage::Read_Trace`.
pub fn Load(
	Paths: &[std::path::PathBuf],
) -> Result<Vec<Hosted::Stage::Record>, String> {
	let mut Out: Vec<Hosted::Stage::Record> = Vec::new();

	for Path in Paths {
		Out.extend(Hosted::Stage::Read_Trace(Path)?);
	}

	Ok(Out)
}

/// Build a sample from existing stage trace JSONL files.
pub fn From_Traces(Paths: &[std::path::PathBuf]) -> Result<Sample, String> {
	Ok(Sample { Stages: Load(Paths)?, ..Default::default() })
}

use crate::Performance::Metrics::Sample::Input::Struct as Sample;
