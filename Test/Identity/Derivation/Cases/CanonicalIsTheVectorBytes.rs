//! # Test::Identity::Derivation::Cases::CanonicalIsTheVectorBytes: Assert every case's `Declared` canonical bytes equal the recorded vector.

/// Assert every case's `Declared` canonical bytes equal the recorded vector.
#[test]
fn CanonicalIsTheVectorBytes() {
	for Each in Cases() {
		assert_eq!(
			Canonical::Fn::Fn(
				Profile::IdentityProfile::Declared,
				&Each.Identity
			),
			Each.Canonical,
			"canonical bytes of {}",
			Each.Name
		);
	}
}

use Identity::{Canonical, Profile};

use crate::Support::Cases::Fn as Cases;
