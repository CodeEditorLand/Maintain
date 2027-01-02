//! # Documentation::Render::Step: one tree's incremental render step
//!
//! ## Contract
//!
//! - `Plan(LandRoot, Target, Active, Input_Digest) -> ErrorResultType<Plan>`:
//!   probe the shared stage cache for the tree's content address; a current hit
//!   returns `Plan::Current` and emits its stage record; a miss returns
//!   `Plan::Affected` without building or recording a build outcome.
//! - `Finish(LandRoot, Target, Decision, Build_Tree) ->
//!   ErrorResultType<Outcome>`: on `Plan::Current` return the outcome
//!   unchanged; on `Plan::Affected` run `Build_Tree`, record the doc directory
//!   digest on exit code zero, and emit the `Maintain.Documentation.<tree>`
//!   stage record with `Cache`/`Why` and input/output digests.
//! - `Fn(LandRoot, Target, Active, Input_Digest, Build_Tree) ->
//!   ErrorResultType<Outcome>`: `Plan` followed by `Finish` for one tree.
//! - `MUST` treat cache I/O as best effort; a cache failure never fails a
//!   rendered tree.
//!
//! ## Limits
//!
//! - The builder owns cleaning, building and `_headers`; this step owns only
//!   the content-addressed decision and record.

/// One tree's incremental render step: `Plan` then `Finish`.
pub fn Fn<F>(
	LandRoot: &Path,
	Target: &DocumentationScope,
	Active: &str,
	Input_Digest: &str,
	Build_Tree: F,
) -> ErrorResultType<crate::Documentation::Render::Outcome::Struct>
where
	F: Fn(
		&Path,
		&DocumentationScope,
	)
		-> ErrorResultType<crate::Documentation::Render::Outcome::Struct>, {
	let Decision = Plan(LandRoot, Target, Active, Input_Digest)?;

	Finish(LandRoot, Target, Decision, Build_Tree)
}

/// Probe one tree and classify it as current or affected.
pub fn Plan(
	LandRoot: &Path,
	Target: &DocumentationScope,
	Active: &str,
	Input_Digest: &str,
) -> ErrorResultType<crate::Documentation::Render::Plan::Enum> {
	let Stage = format!("Maintain.Documentation.{}", Target.Name);

	let Owner =
		"Element/Maintain/Configuration/Source/Documentation/Render/Step.rs";

	let (Decision, Measured) = Hosted::Stage::Measure(
		|| -> ErrorResultType<crate::Documentation::Render::Plan::Enum> {
			let Identity =
				Identity::Fn(LandRoot, Target, Active, Input_Digest)?;

			let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

			let Probe =
				Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
					::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
						LandRoot, Outputs,
					)
				});

			if let Hosted::Stage::Cache::Probe::Hit(Marker) = &Probe {
				let Outcome = crate::Documentation::Render::Outcome::Struct {
					Name: Target.Name.clone(),

					Code: 0,

					Stdout: String::new(),

					Stderr: String::new(),

					Cache: Cache_Status::Hit,

					Why: Why_Rebuilt::Current,

					Input_Digest: Input_Digest.to_string(),

					Output_Digest: Some(Marker.Output_Digest.clone()),

					Changed: false,
				};

				return Ok(crate::Documentation::Render::Plan::Enum::Current(
					Outcome,
				));
			}

			Ok(crate::Documentation::Render::Plan::Enum::Affected {
				Identity,

				Cache: Probe.Cache(),

				Why: Probe.Why(),

				Input_Digest: Input_Digest.to_string(),
			})
		},
	);

	let Detail = match &Decision {
		Ok(crate::Documentation::Render::Plan::Enum::Current(Each)) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Cache_Status::Hit,
				Why_Rebuilt::Current,
			)
			.With_Changed(false)
			.With_Success(true)
			.With_Input(Input_Digest);

			if let Some(Digest) = &Each.Output_Digest {
				Detail = Detail.With_Output(Digest.as_str());
			}

			Some(Detail)
		},

		Ok(crate::Documentation::Render::Plan::Enum::Affected { .. }) => None,

		Err(_) => {
			Some(
				Hosted::Stage::Detail::New(
					Cache_Status::Uncached,
					Why_Rebuilt::Unknown,
				)
				.With_Success(false)
				.With_Input(Input_Digest),
			)
		},
	};

	if let Some(Detail) = Detail {
		let _ = ::Generator::Stage::Record(&Stage, Owner, Measured, Detail);
	}

	Decision
}

/// Build an affected tree, or return a current tree unchanged.
pub fn Finish<F>(
	LandRoot: &Path,
	Target: &DocumentationScope,
	Decision: crate::Documentation::Render::Plan::Enum,
	Build_Tree: F,
) -> ErrorResultType<crate::Documentation::Render::Outcome::Struct>
where
	F: Fn(
		&Path,
		&DocumentationScope,
	)
		-> ErrorResultType<crate::Documentation::Render::Outcome::Struct>, {
	let (Identity, Cache, Why, Input_Digest) = match Decision {
		crate::Documentation::Render::Plan::Enum::Current(Outcome) => {
			return Ok(Outcome);
		},

		crate::Documentation::Render::Plan::Enum::Affected {
			Identity,
			Cache,
			Why,
			Input_Digest,
		} => (Identity, Cache, Why, Input_Digest),
	};

	let Stage = format!("Maintain.Documentation.{}", Target.Name);

	let Owner =
		"Element/Maintain/Configuration/Source/Documentation/Render/Step.rs";

	let ((Outcome, Output_Digest, Changed), Measured) =
		Hosted::Stage::Measure(|| -> (
			ErrorResultType<crate::Documentation::Render::Outcome::Struct>,
			Option<String>,
			bool,
		) {
			match Build_Tree(LandRoot, Target) {
				Ok(mut Outcome) => {
					Outcome.Cache = Cache;

					Outcome.Why = Why;

					Outcome.Input_Digest = Input_Digest.clone();

					if Outcome.Code == 0 {
						let Location = Location::Fn(LandRoot, Target);

						let Outputs =
							::Generator::Provenance::Digest::Declared::Outputs::Fn(
								LandRoot,
								&[Location.as_str()],
							);

						let Output_Digest =
							Hosted::Stage::Cache::Digest_Outputs(&Outputs);

						let Marker = Hosted::Stage::Cache::Marker::New(
							&Stage,
							&Identity,
							&Output_Digest,
							Outputs,
						);

						let Manager =
							Hosted::Stage::Cache::Manager_Of(LandRoot);

						let _ = Hosted::Stage::Cache::Record(
							&Manager, LandRoot, &Identity, &Marker,
						);

						if let Ok(Manifest) =
							crate::Documentation::Publish::Manifest::Fn(LandRoot, Target)
						{
							let _ = crate::Documentation::Publish::Cache::Record(
								LandRoot, &Manifest,
							);
						}

						Outcome.Output_Digest = Some(Output_Digest.clone());

						Outcome.Changed = true;

						(Ok(Outcome), Some(Output_Digest), true)
					} else {
						Outcome.Output_Digest = None;

						Outcome.Changed = false;

						(Ok(Outcome), None, false)
					}
				},

				Err(Cause) => (Err(Cause), None, false),
			}
		});

	let Detail = match &Outcome {
		Ok(Each) => {
			let mut Detail = Hosted::Stage::Detail::New(Cache, Why)
				.With_Changed(Changed)
				.With_Success(Each.Code == 0)
				.With_Input(Input_Digest.as_str());

			if let Some(Digest) = &Output_Digest {
				Detail = Detail.With_Output(Digest.as_str());
			}

			Detail
		},

		Err(_) => {
			Hosted::Stage::Detail::New(Cache, Why)
				.With_Success(false)
				.With_Input(Input_Digest.as_str())
		},
	};

	let _ = ::Generator::Stage::Record(&Stage, Owner, Measured, Detail);

	Outcome
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
use Hosted::Stage::{Cache_Status, Why_Rebuilt};
use ::DocumentationCore::Scope::DocumentationScope;

use crate::Documentation::Render::{Identity, Location};
