//! # Build::Watch::Map: one public watch-loop leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Watch::Map` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Build::Watch` router; behavior is unchanged.

/// Map one normalized changed-file batch to affected stages, shards and checks.
///
/// # Errors
///
/// Returns an error when the impact query, verification selection or
/// test-impact selection cannot be built.
pub fn Fn(Root: &Path, Batch: &Batch) -> Result<Plan, String> {
	let Impact = crate::Validate::Impact::Query(Root, &Batch.Paths)?;

	let Verification = Impact.Plan.clone();

	let Test_Request = crate::Test::Impact::Request {
		Changed: false,

		Affected: Vec::new(),

		Changed_Files: Some(Batch.Paths.clone()),

		Owners: Vec::new(),

		Generators: Vec::new(),

		Shards: Vec::new(),

		Full: false,

		Release: false,
	};

	let Tests = crate::Test::Impact::Build(Root, &Test_Request)?;

	let Full_Fallback = Impact.Full_Fallback;

	let mut Notes: Vec<String> = Vec::new();

	let Stages: Vec<crate::Build::Pipeline::Stage::Enum> = if Batch.Is_Empty() {
		Vec::new()
	} else if Full_Fallback {
		Notes.push(String::from(
			"full fallback: every semantic stage is selected because an unmapped changed file was reported",
		));

		crate::Build::Pipeline::Graph::Order_Stages::Fn(
			crate::Build::Pipeline::Stage::Enum::All(),
		)?
	} else {
		let mut Selected: Vec<crate::Build::Pipeline::Stage::Enum> = Vec::new();

		for ID in &Impact.Stages {
			if let Some(Node) = crate::Build::Pipeline::Stage::Enum::From_ID(ID) {
				if !Selected.contains(&Node) {
					Selected.push(Node);
				}
			}
		}

		crate::Build::Pipeline::Graph::Order_Stages::Fn(&Selected)?
	};

	let Stage_Work:Vec<Stage_Work> = Stages
		.into_iter()
		.map(|Each| {
			let mut Reasons:Vec<String> = Vec::new();

			if Full_Fallback {
				Reasons.push(String::from(
					"full-matrix fallback: an unmapped changed file selects every stage",
				));
			}

			for Path in &Batch.Paths {
				for Selector in
					Each.Inputs().iter().chain(Each.Outputs().iter())

				{
					if crate::Ownership::Collect::Input_Matches(*Selector, Path)

					{
						Reasons.push(format!(
							"changed file {Path} matches stage {} selector {Selector}",

							Each.ID()
						));
					}
				}
			}

			if Reasons.is_empty() {
				Reasons.push(format!(
					"Validate::Impact::Query selected stage {} from the changed files or graph closure",

					Each.ID()
				));
			}

			for Reason in Impact.Stage_Reasons(Each.ID()) {
				if !Reasons.contains(&Reason) {
					Reasons.push(Reason);
				}
			}

			Stage_Work {
				Key:Each.Checkpoint_Key().to_string(),

				Stage:Each,

				Reasons,
			}
		})
		.collect();

	if Batch.Is_Empty() {
		Notes.push(String::from(
			"no changed source or input path: nothing is impacted",
		));
	}

	let Impact_Owners = Impact.Impact_Owners.clone();

	let Cross_Owner = Impact.Cross_Owner.clone();

	let Cross_Shard = Impact.Cross_Shard.clone();

	let Impact_Reasons = Impact.Reasons();

	Ok(Plan {
		Changed: Batch.Paths.clone(),

		Dropped: Batch.Dropped,

		Owners: Impact.Owners.clone(),

		Impact_Owners,

		Fact_Families: Impact.Fact_Families.clone(),

		Artifacts: Impact.Artifacts.clone(),

		Producers: Impact.Producers.clone(),

		Unmapped: Impact.Unmapped.clone(),

		Shards: Impact.Shards.clone(),

		Cross_Owner,

		Cross_Shard,

		Impact_Reasons,

		Stages: Stage_Work,

		Verification,

		Tests,

		Full_Fallback,

		Notes,
	})
}


use super::Batch::Struct as Batch;
use super::Stage_Work::Struct as Stage_Work;
use super::Plan::Struct as Plan;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
