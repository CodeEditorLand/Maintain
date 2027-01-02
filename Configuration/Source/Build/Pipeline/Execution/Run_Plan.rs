//! # Build::Pipeline::Execution::Run_Plan: execute one already-planned stage
//! sequence

pub(crate) fn Fn<D, F>(
	Root: &Path,

	Ordered: Vec<Stage>,

	Selection_Kind: Option<Selection>,

	Digests: D,

	mut Execute: F,

	Force: bool,
) -> Result<Report, String>
where
	D: Fn(&Path, Stage) -> Option<crate::Regenerate::Checkpoint::Digests>,
	F: FnMut(Stage, &Path) -> Result<Stage_Result, String>, {
	let _Bypass = match Force {
		true => Some(crate::Validate::Incremental::Bypass_Scope::Enter()),

		false => None,
	};

	let mut Outcomes: Vec<Stage_Outcome> = Vec::new();

	for Node in Ordered {
		let Outcome = Run_One(Root, Node, &Digests, &mut Execute, Force)?;

		Outcomes.push(Outcome);
	}

	let (Shard_Provenance, Certificate_Outcomes) = Report_Observability(Root);

	Ok(Report {
		Selection: Selection_Kind,

		Stages: Outcomes,

		Passed: true,

		Bypass: Force,

		Verification_Prune: None,

		Impact: None,

		Shard_Provenance,

		Certificate_Outcomes,
	})
}

use std::path::Path;

use crate::Build::Pipeline::{
	Execution::Run_One::Fn as Run_One,
	Maintenance::Report_Observability::Fn as Report_Observability,
	Report::Struct as Report,
	Selection::Enum as Selection,
	Stage::Enum as Stage,
	Stage_Outcome::Struct as Stage_Outcome,
	Stage_Result::Struct as Stage_Result,
};
