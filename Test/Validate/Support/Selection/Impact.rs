//! # Test::Validate::Support::Selection::Impact: Build one change-impact selection plan for the given affected files.

/// Build one change-impact selection plan for the given affected files.
pub(crate) fn Fn(Affected: &[&str]) -> Select::Plan {
	let Request = Select::Request {
		Changed: false,

		Affected: Affected.iter().map(|Each| Each.to_string()).collect(),

		Owners: Vec::new(),

		Generators: Vec::new(),

		Shards: Vec::new(),
	};

	Select::Build(&Root(), &Request).expect("impact plan")
}

use LibraryMaintain::Validate::Select;

use crate::Support::Core::Root::Fn as Root;
