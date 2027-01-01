//! # Test::Identity::Capture::Snapshot::TheInventoryWatchesOnlyExistingSemanticInputs: Assert the inventory watches only existing semantic inputs

/// Assert the inventory watches only existing semantic inputs and never an
/// over-broad metadata, documentation, test, generated, platform or VCS path.
#[test]
fn TheInventoryWatchesOnlyExistingSemanticInputs() {

	let Inventory = crate::Support::InventoryOf::Fn();

	for Excluded in [
		".git",

		".github",

		".cargo",

		"Documentation",

		"Test",

		"tests",

		"Generated",

		"TypeScript",

		"Target",

		"target",

		"node_modules",

		"Model",

		"Temporary",

		"Binary",

		"Candidate",

		"Proposal",

		"gen",
	] {
		assert!(
			!Inventory.Directories.iter().any(|Each| Each == Excluded),

			"over-broad directory {Excluded} was watched: {:?}",

			Inventory.Directories
		);
	}

	assert!(
		!Inventory
			.Directories
			.iter()
			.any(|Each| Each.starts_with("x86_64-") || Each.starts_with("aarch64-")),

		"platform payload directory was watched: {:?}",

		Inventory.Directories
	);

	assert!(!Inventory.Files.iter().any(|Each| Each == ".git"));

	for Excluded in ["README.md", "LICENSE", "package.json", "CHANGELOG.md"] {
		assert!(
			!Inventory.Files.iter().any(|Each| Each == Excluded),

			"metadata file {Excluded} was watched: {:?}",

			Inventory.Files
		);
	}

	for Each in &Inventory.References {
		assert!(
			std::path::Path::new(Each).exists(),

			"watched reference does not exist: {Each}"
		);

		assert!(
			!Each.ends_with("/index"),

			"the volatile git index must not be watched: {Each}"
		);
	}

	let Package = crate::Support::Package::Fn();

	let Lines = Inventory::Directive::Fn(&Inventory);

	for Line in &Lines {
		let Some(Path) = Line.strip_prefix("cargo:rerun-if-changed=") else {
			continue;
		};

		assert!(!Path.contains(".git/index"), "index watch leaked: {Line}");

		let At = std::path::Path::new(Path);

		let Absolute = match At.is_absolute() {
			true => At.to_path_buf(),

			false => Package.join(At),
		};

		assert!(
			Absolute.exists(),

			"watched path does not exist: {Line} ({})",

			Absolute.display()
		);
	}
}

use Identity::Inventory;
