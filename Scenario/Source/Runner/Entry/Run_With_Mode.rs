//! # Scenario::Runner::Entry::Run_With_Mode: Runs one scenario with an explicit cache bypass for Full/Release runs and callers that must execute uncached; telemetry still records the run.
//!
//! ## Contract
//!
//! - `Fn`: Runs one scenario with an explicit cache bypass for Full/Release
//!   runs and callers that must execute uncached; telemetry still records the
//!   run.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Entry`; the parent module owns the shared
//!   contract.

/// Runs one scenario with an explicit cache bypass for Full/Release runs and
/// callers that must execute uncached; telemetry still records the run.
pub fn Fn(
	Land_Root: &Path,

	Scenario: &str,

	DryRun: bool,

	Overrides: &BBTreeMap<String, String>,

	Bypass_Cache: bool,
) -> Result<Run_Result, String> {
	let Definition = Resolve(Scenario)?;

	let (Verdict, Measured) = Hosted::Stage::Measure(|| {
		crate::Cache::Run_Outcome_With(
			Land_Root,
			&Definition,
			DryRun,
			Overrides,
			Bypass_Cache,
			|| Run_Steps(Land_Root, &Definition, DryRun, Overrides),
		)
	});

	let mut Detail = Hosted::Stage::Detail::New(Verdict.Cache, Verdict.Why)
		.With_Success(Verdict.Result.is_ok())
		.With_Changed(Verdict.Recorded);

	if let Some(Digest) = Verdict.Input_Digest.as_ref() {
		Detail = Detail.With_Input(Digest.as_str());
	}

	if let Some(Digest) = Verdict.Output_Digest.as_ref() {
		Detail = Detail.With_Output(Digest.as_str());
	}

	::Generator::Stage::Record(
		"Maintain.Test",
		crate::Cache::Owner,
		Measured,
		Detail,
	);

	Verdict.Result
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use crate::Runner::Entry::Resolve::Fn as Resolve;
use crate::Runner::Entry::Run_Steps::Fn as Run_Steps;
use crate::Runner::RunResult::Struct as Run_Result;
