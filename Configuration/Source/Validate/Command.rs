//! # Validate::Command: the `Maintain Validate` handler
//!
//! ## Contract
//!
//! - `Fn(Only, Strict, JSON, Quiet, Update, Update_Baseline, Dir,
//!   Max_Total_Bytes, Max_File_Bytes, Require, Production) -> Type<()>`:
//!   resolves the Land root, maps the parsed clap fields into
//!   `Options::Struct`, runs `Validate::Run_Gated`, prints the aggregated
//!   report through `Report::Print`, and returns `Ok(())` only when the run
//!   passed.
//! - With the opt-in `Reactor` Cargo feature and `LAND_REACTOR_VALIDATE`
//!   enabled, `Run_Gated` routes the run through `Validate::Proactor`
//!   (single-owner validation session); otherwise it is exactly
//!   `Validate::Run`.
//! - A failed run returns `Runtime::Error::Enum::Refused` with the error and
//!   warning counts; the shared `Hosted::CLI_Main!` entry point prints it and
//!   exits with status 1. Clap refuses an unknown flag with status 2 before
//!   this handler runs.
//! - `MUST NOT` parse flags or decide validator policy here (mechanism: every
//!   field is passed straight into `Options::Struct`).
//!
//! ## Limits
//!
//! - `--Help` is owned by clap on the verb variant, not by this handler.
//! - JSON output goes to stdout; a refused run still prints the JSON report
//!   before the error line goes to stderr.

/// Run the static validation suite over the tree.
///
/// # Errors
///
/// Returns `Enum::Refused` when any selected validator has an error (or a
/// warning under `--Strict`), or the root-resolution error when the Land
/// root cannot be found.
pub fn Fn(
	Only:Option<Vec<String>>,

	Strict:bool,

	JSON:bool,

	Quiet:bool,

	Update:bool,

	Update_Baseline:bool,

	Dir:Option<String>,

	Max_Total_Bytes:Option<String>,

	Max_File_Bytes:Option<String>,

	Require:bool,

	Production:bool,
) -> Type<()> {

	let LandRoot = Root::Fn::Fn()?;

	let Options = crate::Validate::Options::Struct {
		Root:Some(LandRoot),

		Strict,

		JSON,

		Quiet,

		Update,

		Update_Baseline,

		Only,

		Dir,

		Max_Total_Bytes,

		Max_File_Bytes,

		Require,

		Production,
	};

	let Report = crate::Validate::Run_Gated(&Options);

	let Passed = Report.Print(JSON, Quiet, Strict);

	match Passed {
		true => Ok(()),

		false => {
			let Counts = Report.Counts();

			Err(crate::Runtime::Error::Enum::Refused(format!(
				"validation failed: {} error(s), {} warning(s)",

				Counts.Error, Counts.Warning
			)))
		},
	}
}

use crate::Runtime::{Error::Result::Type, Root};
