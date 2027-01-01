//! # Test::Oracle::Support::Member: Find the member named `Name`, panicking when absent.

/// Find the member named `Name`, panicking when absent.
pub(crate) fn Fn<'a>(
	Declaration: &'a Oracle::Record::Declaration::RecordDeclaration,

	Name: &str,
) -> &'a Oracle::Record::Member::RecordMember {
	match Declaration.Members.iter().find(|Each| Each.Name == Name) {
		Some(It) => It,

		None => panic!("{} is not a member", Name),
	}
}

use Oracle;
