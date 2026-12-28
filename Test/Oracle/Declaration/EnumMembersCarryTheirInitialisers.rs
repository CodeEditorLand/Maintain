//! # Test::Oracle::Declaration::EnumMembersCarryTheirInitialisers: Assert enum members carry their initialiser text.

/// Assert enum members carry their initialiser text.
#[test]
fn Fn() {

	let Report = crate::Support::Read::Fn(crate::Config::Fixture::Const);

	let Enumeration = crate::Support::Named::Fn(&Report, "FileType");

	assert_eq!(Enumeration.Members.len(), 2);

	assert_eq!(
		crate::Support::Member::Fn(Enumeration, "Unknown").Kind,

		Oracle::Record::MemberKind::Enum::EnumMember
	);

	assert_eq!(
		crate::Support::Member::Fn(Enumeration, "Unknown").Type.as_deref(),

		Some("0")
	);

	assert_eq!(
		crate::Support::Member::Fn(Enumeration, "File").Type.as_deref(),

		Some("1")
	);
}

use std::path::Path;

use LibraryMaintain::Oracle;
