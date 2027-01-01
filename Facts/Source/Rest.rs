//! # Facts::Rest: Maintain adapter over the shared `Generator::Facts::Rest` spawn
//!
//! ## Contract
//!
//! - `Run(Root)` and `Run_Cancellable(Root, Cancel)` keep the task-417 Rest
//!   Fact stage probe (`Rest::CLI::Run::Inspect::Fact::Stage::Probe`) and stage
//!   telemetry: a hit reports `Hit`/`Current` with the semantic input and
//!   committed-state output digests and returns without spawning `Rest`; a miss
//!   delegates the spawn to the single runner `Generator::Facts::Rest`, then
//!   reports the probed `Cache`/`Why` and output digest.
//! - `MUST NOT` duplicate the binary lookup, process specification or
//!   cancellation watcher; those live in `Generator::Facts::Rest`.
use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicBool, Ordering},
	time::Duration,
};

/// Run the existing `Rest Fact` generator from `Element/Rest`.
///
/// # Errors
///
/// Returns the missing-binary instruction, or the spawn, wait or non-zero
/// exit detail with the binary path.
pub fn Run(Root: &Path) -> Result<(), String> {

	let ((Outcome, Cache, Why, Input_Digest, Output_Digest), Measured) =
		Hosted::Stage::Measure(|| {
			let (Outcome, Cache, Why, Input_Digest, Output_Digest) =
				match Rest::CLI::Run::Inspect::Fact::Stage::Probe(Root) {
					Rest::CLI::Run::Inspect::Fact::Stage::Decision::Hit {
						Input_Digest,
						Output_Digest,
					} => {
						println!(
							"facts: stage cache hit (Rest Fact inputs unchanged)"
						);

						(
							Ok(()),

							Hosted::Stage::Cache_Status::Hit,

							Hosted::Stage::Why_Rebuilt::Current,

							Some(Input_Digest),

							Some(Output_Digest),
						)
					},

					Rest::CLI::Run::Inspect::Fact::Stage::Decision::Miss {
						Input_Digest,
						Cache,
						Why,
					} => {
						let Outcome = ::Generator::Facts::Rest::Run(Root);

						let Why = match &Outcome {
							Ok(()) => Why,

							Err(_) => Hosted::Stage::Why_Rebuilt::Unknown,
						};

						let Output_Digest = match &Outcome {
							Ok(()) => Rest::CLI::Run::Inspect::Fact::Stage::State_Digest(
								Root,
							),

							Err(_) => None,
						};

						(Outcome, Cache, Why, Some(Input_Digest), Output_Digest)
					},
				};

			(Outcome, Cache, Why, Input_Digest, Output_Digest)
		});

	let Changed =
		Outcome.is_ok() && !matches!(Cache, Hosted::Stage::Cache_Status::Hit);

	let Detail = match &Outcome {
		Ok(()) => {
			let mut Detail =
				Hosted::Stage::Detail::New(Cache, Why).With_Changed(Changed);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			if let Some(Digest) = Output_Digest {
				Detail = Detail.With_Output(Digest);
			}

			Detail
		},

		Err(_) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Cache,

				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			Detail
		},
	};

	::Generator::Stage::Record(
		"Rest.Fact",

		"Element/Maintain/Facts/Source/Rest.rs",

		Measured,

		Detail,
	);

	Outcome
}

/// Run the existing `Rest Fact` generator and stop its process tree when
/// `Cancel` is set.
///
/// # Errors
///
/// Returns the missing-binary instruction, the spawn/wait error, the non-zero
/// exit detail or the cancellation message.
pub fn Run_Cancellable(Root: &Path, Cancel: &AtomicBool) -> Result<(), String> {

	let ((Outcome, Cache, Why, Input_Digest, Output_Digest), Measured) =
		Hosted::Stage::Measure(|| {
			let (Outcome, Cache, Why, Input_Digest, Output_Digest) =
				match Rest::CLI::Run::Inspect::Fact::Stage::Probe(Root) {
					Rest::CLI::Run::Inspect::Fact::Stage::Decision::Hit {
						Input_Digest,
						Output_Digest,
					} => {
						println!(
							"facts: stage cache hit (Rest Fact inputs unchanged)"
						);

						(
							Ok(()),

							Hosted::Stage::Cache_Status::Hit,

							Hosted::Stage::Why_Rebuilt::Current,

							Some(Input_Digest),

							Some(Output_Digest),
						)
					},

					Rest::CLI::Run::Inspect::Fact::Stage::Decision::Miss {
						Input_Digest,
						Cache,
						Why,
					} => {
						let Outcome = ::Generator::Facts::Rest::Run_Cancellable(
							Root, Cancel,
						);

						let Why = match &Outcome {
							Ok(()) => Why,

							Err(_) => Hosted::Stage::Why_Rebuilt::Unknown,
						};

						let Output_Digest = match &Outcome {
							Ok(()) => Rest::CLI::Run::Inspect::Fact::Stage::State_Digest(
								Root,
							),

							Err(_) => None,
						};

						(Outcome, Cache, Why, Some(Input_Digest), Output_Digest)
					},
				};

			(Outcome, Cache, Why, Input_Digest, Output_Digest)
		});

	let Changed =
		Outcome.is_ok() && !matches!(Cache, Hosted::Stage::Cache_Status::Hit);

	let Detail = match &Outcome {
		Ok(()) => {
			let mut Detail =
				Hosted::Stage::Detail::New(Cache, Why).With_Changed(Changed);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			if let Some(Digest) = Output_Digest {
				Detail = Detail.With_Output(Digest);
			}

			Detail
		},

		Err(_) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Cache,

				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			Detail
		},
	};

	::Generator::Stage::Record(
		"Rest.Fact",

		"Element/Maintain/Facts/Source/Rest.rs",

		Measured,

		Detail,
	);

	Outcome
}
