//! # Test::Oracle::Member::OptionalPropertySignatureIsAMemberWithItsType: Assert an optional property signature is reported with its kind and type.

/// Assert an optional property signature is reported with its kind and type.
#[test]
fn Fn() {

	let Report = crate::Support::Read::Fn(crate::Config::Fixture::Const);

	let Optional = crate::Support::Member::Fn(
		crate::Support::Named::Fn(&Report, "HoverShape"),

		"optional",
	);

	assert_eq!(Optional.Kind, Oracle::Record::MemberKind::Enum::Property);

	assert_eq!(Optional.Optional, true);

	assert_eq!(Optional.Type.as_deref(), Some("string"));
}

use std::path::Path;

use LibraryMaintain::Oracle;
