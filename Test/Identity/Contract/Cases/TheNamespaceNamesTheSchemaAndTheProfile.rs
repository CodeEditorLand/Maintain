//! # Test::Identity::Contract::Cases::TheNamespaceNamesTheSchemaAndTheProfile: Assert v1 names omit the profile and v2 names carry `Declared` or `Sorted`.

/// Assert v1 names omit the profile and v2 names carry `Declared` or
/// `Sorted`.
#[test]
fn Fn() {

	let Second = Schema::Type::Current;

	assert_eq!(
		Domain::Name::Fn(
			Domain::Question::Enum::Build,

			&Schema::Type::Fn(1).expect("schema 1 is defined"),

			Profile::Enum::Declared
		)
		.Text(),

		"Land.Identity.Build.v1"
	);

	assert_eq!(
		Domain::Name::Fn(
			Domain::Question::Enum::Build,

			&Second,

			Profile::Enum::Declared
		)
		.Text(),

		"Land.Identity.Build.v2.Declared"
	);

	assert_eq!(
		Domain::Name::Fn(
			Domain::Question::Enum::Build,

			&Second,

			Profile::Enum::Sorted
		)
		.Text(),

		"Land.Identity.Build.v2.Sorted"
	);
}

use Identity::{Domain, Profile, Schema};
