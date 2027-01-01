//! # Test::Identity::Derivation::Cases::BuildIsTheVectorKey: Assert every case's build key equals the recorded key and is 64 lower-case hexadecimal characters.

/// Assert every case's build key equals the recorded key and is 64
/// lower-case hexadecimal characters.
#[test]
fn BuildIsTheVectorKey() {

	for Each in Cases() {
		let Key = Fingerprint::Fn(&Each.Identity);

		assert_eq!(Key, Each.Build, "build key of {}", Each.Name);

		assert_eq!(Key.Text().len(), 64, "build key width of {}", Each.Name);

		assert!(
			Key.Text().chars().all(|Each| {
				Each.is_ascii_hexdigit() && !Each.is_ascii_uppercase()
			}),

			"build key of {} is lowercase hexadecimal",

			Each.Name
		);
	}
}

use Identity::Fingerprint;

use crate::Support::Cases::Fn as Cases;
