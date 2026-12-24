//! # Test::Oracle::Support::Named: Find the declaration named `Name`, panicking when absent.

use std::path::Path;

use LibraryMaintain::Oracle;

/// Find the declaration named `Name`, panicking when absent.
pub(crate) fn Fn<'a>(Report:&'a Oracle::Report, Name:&str) -> &'a Oracle::Declaration {
	match Report.Declarations.iter().find(|Each| Each.Name == Name) {
		Some(It) => It,

		None => panic!("{} is not declared", Name),
	}
}
