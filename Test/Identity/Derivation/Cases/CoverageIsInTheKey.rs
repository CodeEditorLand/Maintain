//! # Test::Identity::Derivation::Cases::CoverageIsInTheKey: Assert changing a domain from `Complete` to `Partial` changes the fingerprint.

/// Assert changing a domain from `Complete` to `Partial` changes the
/// fingerprint.
#[test]
fn CoverageIsInTheKey() {

	let Base = Record();

	assert_ne!(
		Fingerprint::Fn(&Identity::IdentityIdentity {
			Configuration:Coverage::IdentityCoverageEnum::Partial(
				Base.Configuration
					.Digest()
					.expect("a complete configuration carries a digest")
					.clone(),
			),
			..Base.clone()
		}),

		Fingerprint::Fn(&Base)
	);
}

use Identity::{Coverage, Fingerprint};

use crate::Support::Record::Fn as Record;
