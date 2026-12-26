//! # Test::Oracle::Declaration::SameFileBaseMembersArriveMarkedInherited: Assert a same-file base resolves and its members arrive as `Inherited`

/// Assert a same-file base resolves and its members arrive as `Inherited`
/// without an unresolved obligation.
#[test]
fn Fn() {

	let Report = crate::Support::Read::Fn(crate::Config::Fixture::Const);

	let Shape = crate::Support::Named::Fn(&Report, "HoverShape");

	assert_eq!(Shape.Heritage, vec!["BaseShape".to_string()]);

	assert_eq!(
		crate::Support::Member::Fn(Shape, "$provideHover").Coverage,

		Oracle::Record::Coverage::Enum::Declared
	);

	assert_eq!(
		crate::Support::Member::Fn(Shape, "optional").Coverage,

		Oracle::Record::Coverage::Enum::Declared
	);

	assert_eq!(
		crate::Support::Member::Fn(Shape, "dispose").Coverage,

		Oracle::Record::Coverage::Enum::Inherited
	);

	// The base resolved, so it must not also be reported as an obligation.
	assert!(!Report.Unresolved.iter().any(|Each| Each.contains("BaseShape")));
}

use std::path::Path;

use LibraryMaintain::Oracle;
