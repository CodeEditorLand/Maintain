//! # Build::Pipeline::Execution::Run_Mode: execute one run mode over the
//! selected stages

pub(crate) fn Fn(
	Root: &Path,

	Selection_Kind: Selection,

	Force: bool,
) -> Result<Report, String> {
	let Bypass = match Force {
		true => Some(crate::Validate::Incremental::Bypass_Scope::Enter()),

		false => None,
	};

	let Ordered = Plan(Root, Selection_Kind)?;

	let mut Outcomes: Vec<Stage_Outcome> = Vec::new();

	let mut Last_Group: Option<crate::Regenerate::Stage::RegenerateStageEnum> =
		None;

	for Node in Ordered {
		if Selection_Kind == Selection::Regenerate {
			if let Some(Group) =
				crate::Regenerate::Stage::RegenerateStageEnum::For_Pipeline_Stage(Node)

			{
				if Last_Group != Some(Group) {
					println!(
						"regenerate: [{}/{}] {}",

						Group.Order(),

						crate::Regenerate::Stage::RegenerateStageEnum::All().len(),

						Group.Label()
					);

					Last_Group = Some(Group);
				}
			}
		}

		let Outcome = Run_One(
			Root,
			Node,
			&Stage_Digests,
			&mut |Node, Root| Execute_Stage(Node, Root, Selection_Kind.Label()),
			Force,
		)?;

		Outcomes.push(Outcome);
	}

	if Selection_Kind == Selection::Regenerate {
		println!(
			"regenerate: all {} stages passed",
			crate::Regenerate::Stage::RegenerateStageEnum::All().len()
		);
	}

	drop(Bypass);

	let Verification_Prune = Maintain_Verification(Root, Force);

	let (Shard_Provenance, Certificate_Outcomes) = Report_Observability(Root);

	let Report = Report {
		Selection: Some(Selection_Kind),

		Stages: Outcomes,

		Passed: true,

		Bypass: Force,

		Verification_Prune,

		Impact: Selection_Impact(Root),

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
	Graph::Plan::Fn as Plan,
	Maintenance::{
		Maintain_Verification::Fn as Maintain_Verification,
		Report_Observability::Fn as Report_Observability,
		Selection_Impact::Fn as Selection_Impact,
	},
	Report::Struct as Report,
	Selection::Enum as Selection,
	Stage_Outcome::Struct as Stage_Outcome,
};
