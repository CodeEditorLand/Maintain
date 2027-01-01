//! # Test::Oracle::Support::Named: Find the declaration named `Name`, panicking when absent.

/// Find the declaration named `Name`, panicking when absent.
pub(crate) fn Fn<'a>(
	Report: &'a Oracle::Record::Report::RecordReportRow,

	Name: &str,
) -> &'a Oracle::Record::Declaration::RecordDeclaration {
	match Report.Declarations.iter().find(|Each| Each.Name == Name) {
		Some(It) => It,

		None => panic!("{} is not declared", Name),
	}
}

use Oracle;
