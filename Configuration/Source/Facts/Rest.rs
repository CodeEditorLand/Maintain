//! # Facts::Rest: locate and run the existing Rest fact generator
//!
//! ## Contract
//!
//! - `Binary(Root) -> Option<PathBuf>`: the Rest executable to run.
//!   `LAND_REST_BIN` wins when set; otherwise the first existing candidate
//!   under `Element/Rest/Target/{debug,release}` and `Target/{debug,release}`.
//! - `Run(Root) -> Result<(), String>`: runs `<binary> Fact` with working
//!   directory `Element/Rest` through `Hosted::Process::Run::Block` with
//!   inherited stdio and no deadline, and refuses a non-zero exit with the exit
//!   code in the message.
//! - `Run_Cancellable(Root, Cancel) -> Result<(), String>`: the same run
//!   through `Hosted::Process`, with a scoped watcher that mirrors `Cancel`
//!   into a `Hosted::Process::Cancellation`; cancellation terminates the whole
//!   process tree and refuses with the cancellation message. Used by
//!   `Facts::Ensure::Auto_Cancellable` (and so by `Facts::Proactor`).
//! - Refuses a missing binary with the exact build and regeneration
//!   instruction; it never invokes cargo or any build system itself.
//!
//! ## Limits
//!
//! - The binary must be built from the current Rest sources to emit the fact
//!   manifest and the staged atomic write; a stale binary runs its old write
//!   path and the post-run freshness check reports the remaining problems.
//! - No environment beyond the inherited process environment is set; the caller
//!   runs from the resolved Land root.

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicBool, Ordering},
	time::Duration,
};

use Hosted::Process::{
	Cancellation,
	Outcome as Process_Outcome,
	Output,
	Run as Process_Run,
	Specification,
	Status,
	Stdin,
};

/// Interval between cancellation-flag checks while a cancellable run is active.
const Poll:Duration = Duration::from_millis(25);

/// The Rest executable candidates in priority order.
fn Candidates(Root:&Path) -> Vec<PathBuf> {
	let Suffix = std::env::consts::EXE_SUFFIX;

	[
		Root.join("Element/Rest/Target/debug").join(format!("Rest{Suffix}")),
		Root.join("Element/Rest/Target/release").join(format!("Rest{Suffix}")),
		Root.join("Target/debug").join(format!("Rest{Suffix}")),
		Root.join("Target/release").join(format!("Rest{Suffix}")),
	]
	.to_vec()
}

/// The Rest executable to run, when one exists.
pub fn Binary(Root:&Path) -> Option<PathBuf> {
	if let Some(Override) = Hosted::Environment::Read::OS("LAND_REST_BIN") {
		let Path = PathBuf::from(Override);

		if Path.is_file() {
			return Some(Path);
		}
	}

	Candidates(Root).into_iter().find(|Each| Each.is_file())
}

/// The inherited-stdio `Rest Fact` command specification.
fn Fact_Specification(Binary:&Path, Directory:&Path) -> Specification {
	let mut Specification = Specification::New(Binary.to_path_buf())
		.With_Arguments([Rest::CLI::Parser::Registry::Fact])
		.With_WorkingDirectory(Directory)
		.With_Stdout(Output::Inherit)
		.With_Stderr(Output::Inherit);

	Specification.Stdin = Stdin::Inherit;

	Specification
}

/// Maps a structured process outcome to the existing `Result<(), String>`.
fn Refuse_Unsuccessful(
	Binary:&Path,

	Outcome:&Process_Outcome,
) -> Result<(), String> {
	match Outcome.Status {
		Status::Exited if Outcome.Success => Ok(()),

		Status::Exited => {
			let Detail = match Outcome.ExitCode {
				Some(Code) => format!("exit code {Code}"),

				None => String::from("signal termination"),
			};

			Err(format!(
				"{} Fact failed with {Detail}; fix the scan error and rerun \
				 `Maintain Facts`",
				Binary.display()
			))
		},

		Status::Cancelled => {
			Err(format!("{} Fact cancelled", Binary.display()))
		},

		Status::TimedOut => {
			Err(format!(
				"{} Fact timed out after {:?}",
				Binary.display(),
				Outcome.Elapsed
			))
		},
	}
}

/// Run the existing `Rest Fact` generator from `Element/Rest`.
///
/// # Errors
///
/// Returns the missing-binary instruction, or the spawn, wait or non-zero
/// exit detail with the binary path.
pub fn Run(Root:&Path) -> Result<(), String> {
	let (Outcome, Measured) = Hosted::Stage::Measure(|| Run_Inner(Root));

	let Detail = match &Outcome {
		Ok(()) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Input_Changed,
			)
			.With_Changed(true)
		},

		Err(_) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false)
		},
	};

	::Generator::Stage::Record(
		"Rest.Fact",
		"Element/Maintain/Configuration/Source/Facts/Rest.rs",
		Measured,
		Detail,
	);

	Outcome
}

fn Run_Inner(Root:&Path) -> Result<(), String> {
	let Binary = Binary(Root).ok_or_else(|| {
		format!(
			"Rest binary not found (looked in Element/Rest/Target and Target); \
			 build it first: cargo build -p Rest --bin Rest"
		)
	})?;

	let Directory = Root.join("Element/Rest");

	println!(
		"facts: regenerating stale Rest facts via {} Fact (cwd {})",
		Binary.display(),
		Directory.display()
	);

	let Outcome = Process_Run::Block(
		&Fact_Specification(&Binary, &Directory),
		&Cancellation::New(),
	)
	.map_err(|Why| format!("run {} Fact: {Why}", Binary.display()))?;

	Refuse_Unsuccessful(&Binary, &Outcome)
}

/// Run the existing `Rest Fact` generator and stop its process tree when
/// `Cancel` is set.
///
/// # Errors
///
/// Returns the missing-binary instruction, the spawn/wait error, the non-zero
/// exit detail or the cancellation message.
pub fn Run_Cancellable(Root:&Path, Cancel:&AtomicBool) -> Result<(), String> {
	let (Outcome, Measured) =
		Hosted::Stage::Measure(|| Run_Cancellable_Inner(Root, Cancel));

	let Detail = match &Outcome {
		Ok(()) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Input_Changed,
			)
			.With_Changed(true)
		},

		Err(_) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false)
		},
	};

	::Generator::Stage::Record(
		"Rest.Fact",
		"Element/Maintain/Configuration/Source/Facts/Rest.rs",
		Measured,
		Detail,
	);

	Outcome
}

fn Run_Cancellable_Inner(Root:&Path, Cancel:&AtomicBool) -> Result<(), String> {
	let Binary = Binary(Root).ok_or_else(|| {
		format!(
			"Rest binary not found (looked in Element/Rest/Target and Target); \
			 build it first: cargo build -p Rest --bin Rest"
		)
	})?;

	let Directory = Root.join("Element/Rest");

	println!(
		"facts: regenerating stale Rest facts via {} Fact (cwd {})",
		Binary.display(),
		Directory.display()
	);

	let Specification = Fact_Specification(&Binary, &Directory);

	let Token = Cancellation::New();

	let Outcome =
		std::thread::scope(|Scope| -> Result<Process_Outcome, String> {
			let Watcher = Token.clone();

			let Watch = Scope.spawn(move || {
				while !Watcher.Is_Cancelled() {
					if Cancel.load(Ordering::Relaxed) {
						Watcher.Cancel();

						return;
					}

					std::thread::sleep(Poll);
				}
			});

			let Result = Process_Run::Block(&Specification, &Token);

			// Release the scoped watcher even when the run finished on its own.
			Token.Cancel();

			let _ = Watch.join();

			Result
				.map_err(|Why| format!("run {} Fact: {Why}", Binary.display()))
		})?;

	Refuse_Unsuccessful(&Binary, &Outcome)
}
