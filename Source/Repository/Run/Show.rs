//! # Repository::Run::Show: the status rendering of one repository
//!
//! ## What this is
//!
//! The multi-line block `Status` prints: the change and submodule counts,
//! then one line per changed path and one per submodule.
//!
//! ## Why it exists
//!
//! The status block is the only rendering that is not one line. Keeping it
//! separate from the dispatcher means the other operations stay a `Line`
//! call, and the change and submodule vocabularies are named once.
//!
//! ## What it refuses
//!
//! - A second walk: the changes and submodules come from the shared status
//!   and submodule readers.
//! - A write failure: the `String` is already in memory, so `writeln!` has
//!   nothing to fail on.
//!
//! Implementation detail: `Fn` is the only function here.

use std::fmt::Write as _;

use crate::{
	Repository::Run::{Label, State},
	Runtime::Error::Result::Type,
};

/// Render one repository's report: a summary, its changes, its submodules.
pub fn Fn(Out:&mut String, Target:&crate::Repository::Struct) -> Type<()> {
	let Summary = crate::Repository::Report::Struct {
		Repository:Target.clone(),

		Changes:crate::Repository::Status::Fn(Target)?,

		Submodules:crate::Repository::Submodules::Fn(Target)?,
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
