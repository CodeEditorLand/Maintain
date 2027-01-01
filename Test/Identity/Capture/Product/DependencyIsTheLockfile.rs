//! # Test::Identity::Capture::Product::DependencyIsTheLockfile: Assert dependency coverage is `Complete` with a 64-character digest.

/// Assert dependency coverage is `Complete` with a 64-character digest.
#[test]
fn DependencyIsTheLockfile() {

	let Each = crate::Support::Captured::Fn();

	assert!(matches!(Each.Dependency, Coverage::IdentityCoverageEnum::Complete(_)));

	assert_eq!(
		Each.Dependency
			.Digest()
			.expect("a complete dependency has a digest")
			.Text()
			.len(),

		64
	);
}

use Identity::{
	Capture,
	Coverage,
	Dependency,
	Digest,
};
