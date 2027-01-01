//! # Repository::Read::Command::Run::Report::Show: the status rendering of one repository
//!
//! ## Contract
//!
//! - `Fn(Out:&mut String, Target:&Repository::RepositoryRepository) -> Type<()>`: append the
//!   status block: `<Path>\t<count> changes\t<count> submodules`, one
//!   `\t<label>\t<path>` line per change and one
//!   `\tsubmodule\t<name>\t<path>\t<state>` line per submodule.
//! - `MUST` take the changes and submodules from `Status::Fn` and
//!   `Submodules::Fn`, never a second walk (mechanism: the two calls).
//! - Refuses a status or submodule read failure by returning it (mechanism:
//!   `Result` via `?`).
//!
//! ## Limits
//!
//! - Does not report a write failure: `Out` is a `String`, so `writeln!` has
//!   nothing to fail on.
//! - Does not sort the changes or submodules; the readers return them sorted.
//! - Does not escape a name or path that contains a tab or newline.
//!
//! Because: the status block is the only rendering that is not one line, so
//! keeping it separate leaves the other operations a `Line` call.

/// Render one repository's report: a summary, its changes, its submodules.
///
/// # Errors
///
/// Returns `Enum::Git` when `Status::Fn` or `Submodules::Fn` cannot read the
/// repository.
pub fn Fn(Out:&mut String, Target:&crate::RepositoryRepository) -> ErrorResultType<()> {

	let Summary = crate::Read::State::Report::StateReportRow {
		Changes:crate::Read::State::Status::Fn(Target)?,

		Repository:Target.clone(),

		Submodules:crate::Gitlink::Declare::Submodules::Fn(Target)?,
	};

	let _ = writeln!(
		Out,

		"{}\t{} changes\t{} submodules",

		Summary.Repository.Path.display(),

		Summary.Changes.len(),

		Summary.Submodules.len()
	);

	for Each in &Summary.Changes {
		let _ = writeln!(
			Out,

			"\t{}\t{}",

			Label::Fn(&Each.Kind),

			Each.Path.display()
		);
	}

	for Each in &Summary.Submodules {
		let _ = writeln!(
			Out,

			"\tsubmodule\t{}\t{}\t{}",

			Each.Name,

			Each.Path.display(),

			State::Fn(Each.Initialised)
		);
	}

	Ok(())
}

use std::fmt::Write as _;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::Read::Command::Run::Word::{Label, State};
