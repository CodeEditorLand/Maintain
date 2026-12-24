//! # Test::Oracle::Support::Member: Find the member named `Name`, panicking when absent.

use std::path::Path;

use LibraryMaintain::Oracle;

/// Find the member named `Name`, panicking when absent.
pub(crate) fn Fn<'a>(
	Declaration:&'a Oracle::Declaration,

	Name:&str,
) -> &'a Oracle::Member {
	match Declaration.Members.iter().find(|Each| Each.Name == Name) {
		Some(It) => It,

		None => panic!("{} is not a member", Name),
	}
}
