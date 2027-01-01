//! # Test::Identity::Derivation::Cases::TheIdentityProfileProducesTheEightPublishedKeys: Assert the 8 published keys replay, including the exact minimal key.

/// Assert the 8 published keys replay, including the exact minimal key.
#[test]
fn TheIdentityProfileProducesTheEightPublishedKeys() {

	let Cases = Cases();

	assert_eq!(Cases.len(), 8, "the published vector count");

	assert_eq!(
		Cases
			.iter()
			.find(|Each| Each.Name == "Minimal")
			.expect("the minimal case")
			.Build
			.Text(),

		"957d875d139f5a5a6a78ae140d69ed7aac447516aeb6ed5465ae78d422b81020"
	);

	for Each in &Cases {
		assert_eq!(Fingerprint::Fn(&Each.Identity), Each.Build);
	}
}

use Identity::Fingerprint;

use crate::Support::Cases::Fn as Cases;
