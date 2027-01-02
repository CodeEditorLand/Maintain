//! # Build::Pipeline::Execution::Run_One: execute and record one stage body

pub(crate) fn Fn<D, F>(
	Root: &Path,

	Node: Stage,

	Digests: &D,

	Execute: &mut F,

	Force: bool,
) -> Result<Stage_Outcome, String>
where
	D: Fn(&Path, Stage) -> Option<crate::Regenerate::Checkpoint::Digests>,
	F: FnMut(Stage, &Path) -> Result<Stage_Result, String>, {
	let Semantic = Digests(Root, Node);

	if !Force {
		if let Some(Checkpoint_Digests) = &Semantic {
			let Probe = crate::Regenerate::Checkpoint::Probe(
				Root,
				Node.Checkpoint_Key(),
				Checkpoint_Digests,
			);

			if Probe.Is_Hit() {
				return Ok(Stage_Outcome {
					Stage: Node,
					ID: Node.ID().to_string(),
					Status: Status::Resumed,
					Cache: Some(Probe.Cache()),
					Why: Some(Probe.Why()),
					Changed: false,
					Detail: String::from("checkpoint current"),
				});
			}
		}
	}

	match Execute(Node, Root) {
		Ok(Result) => {
			if !Force {
				if let Some(Checkpoint_Digests) = &Semantic {
					let _ = crate::Regenerate::Checkpoint::Record(
						Root,
						Node.Checkpoint_Key(),
						Checkpoint_Digests,
					);
				}
			}

			Ok(Stage_Outcome {
				Stage: Node,
				ID: Node.ID().to_string(),
				Status: Status::Ran,
				Cache: match Force {
					true => Some(Hosted::Stage::Cache_Status::Uncached),

					false => None,
				},
				Why: match Force {
					true => Some(Hosted::Stage::Why_Rebuilt::Cache_Disabled),

					false => None,
				},
				Changed: Result.Changed,
				Detail: Result.Detail,
			})
		},

		Err(Why) => Err(Why),
	}
}

use std::path::Path;

use crate::Build::Pipeline::{
	Stage::Enum as Stage,
	Stage_Outcome::Struct as Stage_Outcome,
	Stage_Result::Struct as Stage_Result,
	Status::Enum as Status,
};
