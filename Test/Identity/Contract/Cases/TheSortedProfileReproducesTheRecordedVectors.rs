//! # Test::Identity::Contract::Cases::TheSortedProfileReproducesTheRecordedVectors: Assert the 3 recorded sorted vectors match the `Sorted` profile contract.

/// Assert the 3 recorded sorted vectors match the `Sorted` profile contract.
#[test]
fn TheSortedProfileReproducesTheRecordedVectors() {

	let Vectors = Vectors();

	assert_eq!(Vectors.Sorted.Vectors.len(), 3, "the recorded sorted vectors");

	for Each in Vectors.Sorted.Vectors {
		assert_eq!(
			Profile::IdentityProfile::Sorted
				.Contract(&Each.Domain, &Each.Value)
				.expect("the recorded value is canonical"),

			Each.Digest,

			"the recorded {} digest",

			Each.Name
		);
	}
}

use Identity::Profile;

use crate::Support::Vectors::Fn as Vectors;
