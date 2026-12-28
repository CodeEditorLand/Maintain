//! # Test::Identity::Capture::Digest::EveryDomainDigestIsLowerCaseHexadecimal: Assert every domain digest is lower-case hexadecimal that parses back.

/// Assert every domain digest is lower-case hexadecimal that parses back.
#[test]
fn Fn() {

	let Each = crate::Support::Captured::Fn();

	for Domain in [&Each.Revision, &Each.Dependency, &Each.Configuration] {
		let Text = Domain.Digest().expect("the domain was captured").Text();

		assert_eq!(Text, Text.to_lowercase());

		assert!(Digest::Type::Parse(Text).is_some());
	}
}

use std::cell::RefCell;

use Identity::{
	Capture,
	Configuration,
	Coverage,
	Dependency,
	Digest,
	Error,
	Fingerprint,
	Inventory,
	Profile,
	Schema,
	Snapshot,
	Struct,
};
