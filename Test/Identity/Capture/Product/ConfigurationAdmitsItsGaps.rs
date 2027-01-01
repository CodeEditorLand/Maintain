//! # Test::Identity::Capture::Product::ConfigurationAdmitsItsGaps: Assert configuration coverage is `Partial` with a 64-character digest.

/// Assert configuration coverage is `Partial` with a 64-character digest.
#[test]
fn ConfigurationAdmitsItsGaps() {

	let Each = crate::Support::Captured::Fn();

	assert!(matches!(Each.Configuration, Coverage::IdentityCoverageEnum::Partial(_)));

	assert_eq!(
		Each.Configuration
			.Digest()
			.expect("a partial configuration still has a digest")
			.Text()
			.len(),

		64
	);
}

use Identity::{
	Capture,
	Configuration,
	Coverage,
	Digest,
};
