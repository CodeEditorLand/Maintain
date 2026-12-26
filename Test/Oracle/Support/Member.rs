//! # Test::Oracle::Support::Member: Find the member named `Name`, panicking when absent.

/// Find the member named `Name`, panicking when absent.
pub(crate) fn Fn<'a>(
	Declaration:&'a Oracle::Record::Declaration::Struct,

	Name:&str,
) -> &'a Oracle::Record::Member::Struct {

	match Declaration.Members.iter().find(|Each| Each.Name == Name) {
		Some(It) => It,

		None => panic!("{} is not a member", Name),
	}
}

use std::path::Path;

use LibraryMaintain::Oracle;
