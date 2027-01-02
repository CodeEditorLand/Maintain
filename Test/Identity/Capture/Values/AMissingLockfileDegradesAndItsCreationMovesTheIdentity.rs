//! # Test::Identity::Capture::Values::AMissingLockfileDegradesAndItsCreationMovesTheIdentity: assert a missing lockfile degrades dependency coverage and creating it moves the identity

/// Assert a missing lockfile degrades dependency coverage and creating it
/// moves the identity.
#[test]
fn AMissingLockfileDegradesAndItsCreationMovesTheIdentity() {
	let Package = TestSupport::Scratch::Dir::Fn("Maintain-Identity", "package");

	let Lock = Package.join("Cargo.lock");

	let Absent = Inventory::Read::Fn(&Package)
		.expect("a package with no lockfile is declared");

	assert!(Absent.Lock.is_none());

	assert!(Absent.Absent.iter().any(|Each| Each.ends_with("Cargo.lock")));

	assert!(
		Dependency::Fn(
			Schema::IdentitySchema::Current,
			Profile::IdentityProfile::Declared,
			&Absent
		)
		.is_err()
	);

	let (Before, _) =
		Capture::Fn(&Absent, Environment).expect("the capture still succeeds");

	assert!(matches!(
		Before.Dependency,
		Coverage::IdentityCoverageEnum::Unresolved
	));

	std::fs::write(&Lock, "version = 4\n").expect("the lockfile is writable");

	let Present = Inventory::Read::Fn(&Package)
		.expect("the inventory reads the package again");

	assert!(Present.Lock.is_some());

	assert!(Present.Absent.is_empty());

	let (After, _) =
		Capture::Fn(&Present, Environment).expect("the capture still succeeds");

	assert!(After.Dependency.Digest().is_some());

	assert_ne!(Fingerprint::Fn(&Before), Fingerprint::Fn(&After));

	std::fs::remove_dir_all(&Package)
		.expect("the temporary package is removable");
}

use Identity::{
	Capture,
	Coverage,
	Dependency,
	Digest,
	Fingerprint,
	Inventory,
	Profile,
	Schema,
};

use crate::Support::Environment::Fn as Environment;
