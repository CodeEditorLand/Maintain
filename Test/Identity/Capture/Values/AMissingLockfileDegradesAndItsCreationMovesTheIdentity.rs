//! # Test::Identity::Capture::Values::AMissingLockfileDegradesAndItsCreationMovesTheIdentity: Assert a missing lockfile degrades dependency coverage and creating it

/// Assert a missing lockfile degrades dependency coverage and creating it
/// moves the identity.
#[test]
fn Fn() {

	let Package = std::env::temp_dir()
		.join(format!("Maintain-Identity-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Package);

	std::fs::create_dir_all(&Package)
		.expect("the temporary package is writable");

	let Lock = Package.join("Cargo.lock");

	let Absent = Inventory::Read::Fn(&Package)
		.expect("a package with no lockfile is declared");

	assert!(Absent.Lock.is_none());

	assert!(Absent.Absent.iter().any(|Each| Each.ends_with("Cargo.lock")));

	assert!(
		Dependency::Fn(Schema::Type::Current, Profile::Enum::Declared, &Absent)
			.is_err()
	);

	let (Before, _) =
		Capture::Fn(&Absent, Environment).expect("the capture still succeeds");

	assert!(matches!(Before.Dependency, Coverage::Enum::Unresolved));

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

use std::cell::RefCell;

use Identity::{
	Capture,
	Configuration,
	Coverage,
	Dependency,
	Digest,
	Error,
	Fingerprint,
	Inventory,
	Profile,
	Schema,
	Snapshot,
	Struct,
};

use crate::Support::Environment::Fn as Environment;
