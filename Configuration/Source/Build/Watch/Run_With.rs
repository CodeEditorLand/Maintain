//! # Build::Watch::Run_With: one public watch-loop leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Watch::Run_With` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Watch` router; behavior is unchanged.

/// `Run` with the stage, verification and test executors injected.
///
/// # Errors
///
/// Returns the injected stage or test error, or the single-builder lock
/// refusal before any stage runs.
pub fn Fn<Stage_Run, Verification_Run, Test_Run>(
	Root: &Path,

	Plan: &Plan,

	DryRun: bool,

	Stage_Run: Stage_Run,

	Verification_Run: Verification_Run,

	Test_Run: Test_Run,
) -> Result<Report, String>
where
	Stage_Run: FnOnce(
		&[crate::Build::Pipeline::Stage::Enum],
	)
		-> Result<Option<crate::Build::Pipeline::Report::Struct>, String>,
	Verification_Run: FnOnce(
		&crate::Validate::Select::Plan,
	) -> Vec<crate::Gate::Outcome::GateOutcomeRow>,
	Test_Run: FnOnce(
		&crate::Test::Impact::Plan,
	) -> Result<crate::Test::Impact::Summary, String>, {
	if DryRun {
		return Ok(Report {
			Dry_Run: true,

			Stages: Plan.Stages.len(),

			Pipeline: None,

			Verification: Vec::new(),

			Tests: crate::Test::Impact::Summary::default(),

			Passed: true,

			Verification_Prune: None,

			Impact: None,

			Shard_Provenance: None,

			Certificate_Outcomes: None,
		});
	}

	if Plan.Is_Unchanged() {
		return Ok(Report {
			Dry_Run: false,

			Stages: 0,

			Pipeline: None,

			Verification: Vec::new(),

			Tests: crate::Test::Impact::Summary::default(),

			Passed: true,

			Verification_Prune: None,

			Impact: None,

			Shard_Provenance: None,

			Certificate_Outcomes: None,
		});
	}

	let _Lock = if Plan.Stages.is_empty() {
		None
	} else {
		match crate::Build::Transaction::Lock::Fn(Root) {
			Ok(Guard) => Some(Guard),

			Err(Cause) => {
				return Err(format!(
					"watch: another build holds the single-builder lock: {Cause}"
				));
			},
		}
	};

	let Pipeline = if Plan.Stages.is_empty() {
		None
	} else {
		let Stages: Vec<crate::Build::Pipeline::Stage::Enum> =
			Plan.Stages.iter().map(|Each| Each.Stage).collect();

		Stage_Run(&Stages)?
	};

	let Verification = if Plan.Verification.Validators.is_empty()
		&& Plan.Verification.Gates.is_empty()
		&& Plan.Verification.Mode == crate::Validate::Select::Mode::Unchanged
	{
		Vec::new()
	} else {
		Verification_Run(&Plan.Verification)
	};

	let Verification_Passed = Verification.iter().all(|Each| Each.Passed);

	let Tests = if Verification_Passed {
		Test_Run(&Plan.Tests)?
	} else {
		crate::Test::Impact::Summary::default()
	};

	let Pipeline_Passed = match &Pipeline {
		Some(Each) => Each.Passed,

		None => true,
	};

	let Passed = Pipeline_Passed && Verification_Passed && Tests.Failed == 0;

	let (Shard_Provenance, Certificate_Outcomes) =
		if Root.as_os_str().is_empty() {
			(None, None)
		} else {
			(
				Some(crate::Provenance::Shard::Report_JSON(Root)),
				Some(crate::Validate::Certificate::Outcomes_JSON(Root)),
			)
		};

	Ok(Report {
		Dry_Run: false,

		Stages: Plan.Stages.len(),

		Pipeline,

		Verification,

		Tests,

		Passed,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance,

		Certificate_Outcomes,
	})
}


use super::Plan::Struct as Plan;
use super::Report::Struct as Report;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
