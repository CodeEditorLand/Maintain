//! # Performance::Metrics::Sample::Verification: build a verification sample from process telemetry and the shared ledger
//!
//! ## Contract
//!
//! - `Fn(Root, Selection::Counts::Struct, Selection::Test::Struct,
//!   Parallel_Lanes) -> Sample::Input::Struct`: build a verification sample
//!   from the process stage ring, shared cache and execution counters plus the
//!   shared verification ledger view at `Root`.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Build a verification sample from the process stage ring, shared cache and
/// execution counters plus the shared verification ledger view at `Root`.
pub fn Fn(
	Root: &std::path::Path,

	Selection: Option<Selection>,

	Test: Option<Test_Selection>,

	Parallel_Lanes: Option<usize>,
) -> Sample {
	let mut Sample = Process_Sample(Selection, None);

	Sample = Bind_Cache_Layout(Root, Sample);

	Sample = Bind_Shard_Provenance(Root, Sample);

	Sample.Test = Test;

	Sample.Outcomes = crate::Validate::Incremental::Outcomes(Root);

	Sample.Parallel_Lanes = Parallel_Lanes;

	Sample
}

use crate::Performance::Metrics::{
	Sample::{
		Bind::{
			Cache_Layout as Bind_Cache_Layout,
			Shard_Provenance as Bind_Shard_Provenance,
		},
		Input::Struct as Sample,
		Process::Fn as Process_Sample,
	},
	Selection::{Counts::Struct as Selection, Test::Struct as Test_Selection},
};
