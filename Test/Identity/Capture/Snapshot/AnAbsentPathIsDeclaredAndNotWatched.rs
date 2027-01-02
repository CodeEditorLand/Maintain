//! # Test::Identity::Capture::Snapshot::AnAbsentPathIsDeclaredAndNotWatched: assert an absent lockfile is declared and never emitted as a `rerun-if-changed` directive

/// Assert an absent lockfile is declared and never emitted as a
/// `rerun-if-changed` directive.
#[test]
fn AnAbsentPathIsDeclaredAndNotWatched() {
	let Inventory = crate::Support::InventoryOf::Fn();

	// The package has no lockfile of its own: the workspace's sits above it,
	// and the path that was looked for and not found is a declared absence.
	assert!(!Inventory.Absent.is_empty());

	assert!(Inventory.Absent.iter().all(|Each| Each.ends_with("Cargo.lock")));

	// Cargo treats a declared path that does not exist as stale on every
	// build, so the absence is recorded in the identity and never watched.
	let Lines = Inventory::Directive::Fn(&Inventory);

	for Each in &Inventory.Absent {
		assert!(
			!Lines
				.iter()
				.any(|Line| Line == &format!("cargo:rerun-if-changed={Each}")),
			"{Each} is absent, so watching it would rerun every build"
		);
	}
}

use Identity::{Capture, Inventory, Snapshot};
