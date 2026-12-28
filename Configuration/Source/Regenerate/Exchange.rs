//! # Regenerate::Exchange: locate and run the Exchange generation owner
//!
//! ## Contract
//!
//! - `Binary(Root) -> Option<PathBuf>`: the Exchange executable to run.
//!   `LAND_EXCHANGE_BIN` wins when set; otherwise the first existing candidate
//!   under `Element/Exchange/Target/{debug,release}` and
//!   `Target/{debug,release}`.
//! - `Run(Root) -> Result<(), String>`: runs `<binary> Generation --Root
//!   <Root>` with working directory `Root` through
//!   `Hosted::Process::Run::Block` and refuses a missing binary or non-zero
//!   exit with the exact build or exit detail.
//! - `MUST NOT` invoke cargo or any build system.

/// The Exchange executable candidates in priority order.
fn Candidates(Root:&Path) -> Vec<PathBuf> {

	let Suffix = std::env::consts::EXE_SUFFIX;

	[
		Root.join("Element/Exchange/Target/debug")
			.join(format!("Exchange{Suffix}")),

		Root.join("Element/Exchange/Target/release")
			.join(format!("Exchange{Suffix}")),

		Root.join("Target/debug").join(format!("Exchange{Suffix}")),

		Root.join("Target/release").join(format!("Exchange{Suffix}")),
	]
	.to_vec()
}

/// The Exchange executable to run, when one exists.
pub fn Binary(Root:&Path) -> Option<PathBuf> {

	if let Some(Override) = std::env::var_os("LAND_EXCHANGE_BIN") {
		let Path = PathBuf::from(Override);

		if Path.is_file() {
			return Some(Path);
		}
	}

	Candidates(Root).into_iter().find(|Each| Each.is_file())
}

/// Run `Exchange Generation --Root <Root>` with inherited stdio.
///
/// # Errors
///
/// Returns the missing-binary instruction, or the spawn, wait or non-zero
/// exit detail with the binary path.
pub fn Run(Root:&Path) -> Result<(), String> {

	let Binary = Binary(Root).ok_or_else(|| {
		String::from(
			"Exchange binary not found (looked in Element/Exchange/Target and \
			 Target); build it first: cargo build -p Exchange --bin Exchange",
		)
	})?;

	let Root_Text = Root.display().to_string();

	let mut Specification = Specification::New(Binary.clone())
		.With_Arguments([
			String::from("Generation"),

			String::from("--Root"),

			Root_Text.clone(),
		])
		.With_WorkingDirectory(Root.to_path_buf())
		.With_Stdout(Output::Inherit)
		.With_Stderr(Output::Inherit);

	Specification.Stdin = Stdin::Inherit;

	println!(
		"regenerate: Exchange Generation via {} Generation --Root {}",

		Binary.display(),

		Root_Text
	);

	let Outcome = Process_Run::Block(&Specification, &Cancellation::New())
		.map_err(|Why| format!("run {} Generation: {Why}", Binary.display()))?;

	match Outcome.Status {
		Status::Exited if Outcome.Success => Ok(()),

		Status::Exited => {
			let Detail = match Outcome.ExitCode {
				Some(Code) => format!("exit code {Code}"),

				None => String::from("signal termination"),
			};

			Err(format!(
				"{} Generation failed with {Detail}; refresh \
				 Element/Exchange/Configuration/Generated/Generation.json",
				Binary.display()
			))
		},

		Status::Cancelled => {
			Err(format!("{} Generation cancelled", Binary.display()))
		},

		Status::TimedOut => {
			Err(format!(
				"{} Generation timed out after {:?}",

				Binary.display(),

				Outcome.Elapsed
			))
		},
	}
}

use std::path::{Path, PathBuf};

use Hosted::Process::{
	Cancellation,
	Output,
	Run as Process_Run,
	Specification,
	Status,
	Stdin,
};
