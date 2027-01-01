//! # Test::Identity::Contract::Cases::TheNamespaceNamesTheSchemaAndTheProfile: Assert v1 names omit the profile and v2 names carry `Declared` or `Sorted`.

/// Assert v1 names omit the profile and v2 names carry `Declared` or
/// `Sorted`.
#[test]
fn TheNamespaceNamesTheSchemaAndTheProfile() {

	let Second = Schema::IdentitySchema::Current;

	assert_eq!(
		Domain::Name::Fn(
			Domain::Question::DomainQuestion::Build,

			&Schema::IdentitySchema::Fn(1).expect("schema 1 is defined"),

			Profile::IdentityProfile::Declared
		)
		.Text(),

		"Land.Identity.Build.v1"
	);

	assert_eq!(
		Domain::Name::Fn(
			Domain::Question::DomainQuestion::Build,

			&Second,

			Profile::IdentityProfile::Declared
		)
		.Text(),

		"Land.Identity.Build.v2.Declared"
	);

	assert_eq!(
		Domain::Name::Fn(
			Domain::Question::DomainQuestion::Build,

			&Second,

			Profile::IdentityProfile::Sorted
		)
		.Text(),

		"Land.Identity.Build.v2.Sorted"
	);
}

use Identity::{Domain, Profile, Schema};
