//! # Build::Pipeline::Execution::Run_Stages_Mode: execute an explicit stage
//! subset in the requested mode

pub(crate) fn Fn(
	Root: &Path,

	Stages: &[Stage],

	Force: bool,

	Maintain: bool,
) -> Result<Report, String> {
	let Bypass = match Force {
		true => Some(crate::Validate::Incremental::Bypass_Scope::Enter()),

		false => None,
	};

	let Ordered = Order_Stages(Stages)?;

	let mut Outcomes: Vec<Stage_Outcome> = Vec::new();

	for Node in Ordered {
		let Outcome = Run_One(
			Root,
			Node,
			&Stage_Digests,
			&mut |Node, Root| Execute_Stage(Node, Root, "pipeline"),
			Force,
		)?;

		Outcomes.push(Outcome);
	}

	drop(Bypass);

	let Verification_Prune = match Maintain {
		true => Maintain_Verification(Root, Force),

		false => None,
	};

	let (Shard_Provenance, Certificate_Outcomes) = Report_Observability(Root);

	let Report = Report {
		Selection: None,

		Stages: Outcomes,

		Passed: true,

		Bypass: Force,

		Verification_Prune,

		Impact: None,

		Shard_Provenance,

		Certificate_Outcomes,
	};

	let _ = crate::Performance::Metrics::Emit::Pipeline::Fn(Root, &Report);

	let _ = Hosted::Scan::Cache::Collect_After_Write(Root);

	Ok(Report)
}

use std::path::Path;

use crate::Build::Pipeline::{
	Digest::Stage_Digests::Fn as Stage_Digests,
	Execution::{
		Execute_Stage::Fn as Execute_Stage,
		Run_One::Fn as Run_One,
	},
	Graph::Order_Stages::Fn as Order_Stages,
	Maintenance::{
		Maintain_Verification::Fn as Maintain_Verification,
		Report_Observability::Fn as Report_Observability,
	},
	Report::Struct as Report,
	Selection::Enum as Selection,
	Stage::Enum as Stage,
	Stage_Outcome::Struct as Stage_Outcome,
};
