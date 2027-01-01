//! # Test::Identity::Contract::Cases::AProfileChangesTheKeyOfOneRecord: Assert the default fingerprint equals the `Declared` profile, differs from `Sorted`, and both are 64 characters.

/// Assert the default fingerprint equals the `Declared` profile, differs from
/// `Sorted`, and both are 64 characters.
#[test]
fn AProfileChangesTheKeyOfOneRecord() {
	let Identity = Record();

	let Default = Fingerprint::Fn(&Identity);

	let Named =
		Fingerprint::Under::Fn(Profile::IdentityProfile::Declared, &Identity);

	let Other =
		Fingerprint::Under::Fn(Profile::IdentityProfile::Sorted, &Identity);

	assert_eq!(Default, Named);

	assert_ne!(Named, Other);

	assert_eq!(Named.Text().len(), 64);

	assert_eq!(Other.Text().len(), 64);
}

use Identity::{Fingerprint, Profile};

use crate::Support::Record::Fn as Record;
