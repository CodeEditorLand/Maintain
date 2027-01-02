//! # Scenario::Runner::Step::Path::Log_Path: Resolves one run-scoped log file path: an explicit `Key` argument (absolute or relative to the log directory) or `<directory>/<prefix>.<suffix>`.
//!
//! ## Contract
//!
//! - `Fn`: Resolves one run-scoped log file path: an explicit `Key` argument
//!   (absolute or relative to the log directory) or
//!   `<directory>/<prefix>.<suffix>`.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Path`; the parent module owns the
//!   shared contract.

/// Resolves one run-scoped log file path: an explicit `Key` argument (absolute
/// or relative to the log directory) or `<directory>/<prefix>.<suffix>`.
pub(in crate::Runner) fn Fn(
	Step: &Step,

	Context: &Context,

	State: &mut State,

	Key: &str,

	Prefix: &str,

	Suffix: &str,
) -> Result<PathBuf, String> {
	let Directory = Log_Directory(State, Context)?;

	match Arg(Step, Context, Key).filter(|Value| !Value.is_empty()) {
		Some(Text) => {
			let Candidate = PathBuf::from(&Text);

			if Candidate.is_absolute() {
				Ok(Candidate)
			} else {
				Ok(Directory.join(Candidate))
			}
		},

		None => {
			Ok(Directory
				.join(format!("{}.{Suffix}", Sanitize_File_Name(Prefix))))
		},
	}
}

use std::path::PathBuf;

use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Path::Log_Directory::Fn as Log_Directory;
use crate::Runner::Step::Path::Sanitize_File_Name::Fn as Sanitize_File_Name;
