//! # ValidateModel::Options: the flags every static validator reads
//!
//! ## Contract
//!
//! - `ValidateModelOptionsRow`: one option bag shared by every validator: repository root,
//!   severity/printing flags, the baseline update switch, the `--Only` selector
//!   and the bundle DCE budget switches.
//! - `Root_Path`: the explicit root, or the Land root found by walking up from
//!   the working directory through `Runtime::Root::Fn::Fn`; a missing root
//!   falls back to the current directory so a validator still reports instead
//!   of crashing.
//! - `Only_Names`: `--Only a,b` split into trimmed non-empty validator names;
//!   `None` when the flag was omitted.
//! - `MUST NOT` parse command-line arguments itself: the clap verb in
//!   `CLI::Verb::Enum` owns the spelling and `Validate::Command::Fn` maps the
//!   parsed fields into this bag.
//!
//! ## Limits
//!
//! - Flags are global to a run; a validator reads only the ones it owns.
//! - `Max_Total_Bytes` and `Max_File_Bytes` stay as raw strings so an invalid
//!   value is reported by the bundle validator rather than refused by clap.

use std::path::PathBuf;

/// The shared option bag for one validation run.
#[derive(Debug, Clone, Default)]
pub struct ValidateModelOptionsRow {

	/// Repository root; `None` resolves through `Runtime::Root`.
	pub Root: Option<PathBuf>,

	/// Fail on warnings as well as errors.
	pub Strict: bool,

	/// Print one JSON report.
	pub JSON: bool,

	/// Suppress `Pass` and `Info` rows.
	pub Quiet: bool,

	/// Refresh the shared-framework ratchet baseline; removal-only, so the
	/// update only lowers or preserves existing counts and never adds an
	/// unmeasured allowance.
	pub Update_Baseline: bool,

	/// Run only these validator names; every validator when `None`.
	pub Only: Option<Vec<String>>,

	/// Explicit built-output directory for the bundle DCE scan.
	pub Directory: Option<String>,

	/// Total JS budget in bytes, raw flag text.
	pub Max_Total_Bytes: Option<String>,

	/// Per-file budget in bytes, raw flag text.
	pub Max_File_Bytes: Option<String>,

	/// Fail when no build output exists for the bundle DCE scan.
	pub Require: bool,

	/// Treat bundle DCE markers as failures.
	pub Production: bool,

	/// Bypass the shared verification pass-outcome cache and run every
	/// selected validator body; set by `--Full` / `--Release`.
	pub No_Cache: bool,
}

impl ValidateModelOptionsRow {

	/// The repository root this run reads.
	pub fn Root_Path(&self) -> PathBuf {
		match &self.Root {
			Some(Path) => Path.clone(),

			None => {
				::Runtime::Root::Fn::Fn().unwrap_or_else(|_| {
					std::env::current_dir()
						.unwrap_or_else(|_| PathBuf::from("."))
				})
			},
		}
	}

	/// The `--Only` names, trimmed and without empty entries.
	pub fn Only_Names(&self) -> Option<Vec<String>> {
		self.Only.as_ref().map(|Each| {
			Each.iter()
				.map(|Name| Name.trim().to_string())
				.filter(|Name| !Name.is_empty())
				.collect()
		})
	}
}
