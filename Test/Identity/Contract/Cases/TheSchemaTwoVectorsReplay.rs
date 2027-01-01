//! # Test::Identity::Contract::Cases::TheSchemaTwoVectorsReplay: Assert all 8 schema-2 cases match their recorded canonical bytes and build keys under both profiles.

/// Assert all 8 schema-2 cases match their recorded canonical bytes and build
/// keys under both profiles.
#[test]
fn TheSchemaTwoVectorsReplay() {
	let Vectors = Vectors();

	assert_eq!(Vectors.Cases.len(), 8, "the schema-2 vector count");

	for Each in Vectors.Cases {
		assert_eq!(
			Canonical::Fn::Fn(
				Profile::IdentityProfile::Declared,
				&Each.Identity
			),
			Each.Canonical.Declared,
			"Identity canonical bytes of {}",
			Each.Name
		);

		assert_eq!(
			Canonical::Fn::Fn(Profile::IdentityProfile::Sorted, &Each.Identity),
			Each.Canonical.Sorted,
			"Sorted canonical bytes of {}",
			Each.Name
		);

		assert_eq!(
			Fingerprint::Under::Fn(
				Profile::IdentityProfile::Declared,
				&Each.Identity
			),
			Each.Build.Declared,
			"Identity key of {}",
			Each.Name
		);

		assert_eq!(
			Fingerprint::Under::Fn(
				Profile::IdentityProfile::Sorted,
				&Each.Identity
			),
			Each.Build.Sorted,
			"Sorted key of {}",
			Each.Name
		);
	}
}

use Identity::{Canonical, Fingerprint, Profile};

use crate::Support::Vectors::Fn as Vectors;
