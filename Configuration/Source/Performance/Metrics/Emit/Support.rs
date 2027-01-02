//! # Performance::Metrics::Emit::Support: private sample preparation helpers for the emit owners
//!
//! ## Contract
//!
//! - `Emit::Support::Preserve_Pipeline(Root, Sample::Input::Struct) ->
//!   Sample::Input::Struct`: carry the last stored `Build::Pipeline` projection
//!   into a sample that does not supply one.
//! - `Emit::Support::Clear_Bypass_Prune(Sample::Input::Struct)`: clear
//!   verification and package prune snapshots for an explicit bypass emit.
//! - `Emit::Support::Clear_Release_Prune(Sample::Input::Struct)`: clear
//!   process-wide `Last_Prune` snapshots for a release/full test selection.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Carry the last stored `Build::Pipeline` projection into a metrics sample
/// that does not supply one, so verification/test/gate emitters never drop the
/// pipeline rows written by `Emit::Pipeline::Fn` earlier in the same run (for
/// example a watch cycle runs stages before emitting verification/test
/// metrics). One stored report slot; no second cache or table.
pub(crate) fn Preserve_Pipeline(
	Root: &std::path::Path,
	mut Sample: Sample,
) -> Sample {
	if Sample.Pipeline.is_none() {
		if let Ok(Some(Existing)) = Read_Report(Root) {
			Sample.Pipeline = Existing.Pipeline;
		}
	}

	Sample
}

/// Clear verification and package prune snapshots for an explicit
/// Full/Release bypass emit that has no `Selection::Test::Struct` to carry the
/// Release flag (for example Gate::Fn under an active bypass scope or a CLI
/// Test scenario run). Bypass runs perform no verification/package prune, so a
/// previous process-wide `Last_Prune` must not be projected as this run's
/// outcome; the stored Pipeline row is preserved by
/// `Emit::Support::Preserve_Pipeline`.
pub(crate) fn Clear_Bypass_Prune(Sample: &mut Sample) {
	Sample.Verification_Prune = None;

	Sample.Package_Prune = None;
}

/// Clear the process-wide `Last_Prune` snapshots for a release/full test
/// selection: Full and Release plans skip verification maintenance and
/// package-cache auto-prune (`Test::Cache::Maintain` returns early on
/// `Mode::Full`), so the metrics report must not present a prior cycle's prune
/// as this run's outcome. The stored Pipeline row (with its own
/// `Verification_Prune: None` for bypass cycles) is preserved by
/// `Emit::Support::Preserve_Pipeline`.
pub(crate) fn Clear_Release_Prune(Sample: &mut Sample) {
	if Sample.Test.as_ref().is_some_and(|Each| Each.Release || Each.Full) {
		Sample.Verification_Prune = None;

		Sample.Package_Prune = None;
	}
}

use crate::Performance::Metrics::{
	Sample::Input::Struct as Sample,
	Store::Report::Read as Read_Report,
};
