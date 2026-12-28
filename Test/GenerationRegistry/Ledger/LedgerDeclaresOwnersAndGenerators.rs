//! # Test::GenerationRegistry::Ledger::LedgerDeclaresOwnersAndGenerators: The ledger declares unique owners and unique generator rows with real

/// The ledger declares unique owners and unique generator rows with real
/// sources and known statuses and renderers.
#[test]
fn Fn() {

	let Root = crate::Support::RepoRoot::Fn();

	let Ledger = crate::Support::Ledger::Fn(&Root);

	assert_eq!(Ledger.Schema, "Land.Generation/1");

	assert!(!Ledger.Owners.is_empty(), "ledger declares owners");

	let mut Owners:BTreeSet<String> = BTreeSet::new();

	for Owner in &Ledger.Owners {
		assert!(!Owner.Name.is_empty(), "owner Name is non-empty");

		assert!(
			Owners.insert(Owner.Name.clone()),

			"duplicate owner: {}",

			Owner.Name
		);

		assert_eq!(
			Owner.Root,

			format!("Element/{}", Owner.Name),

			"owner root matches Element/<Name>"
		);

		assert!(
			Root.join(&Owner.Root).is_dir(),

			"owner root missing: {}",

			Owner.Root
		);

		assert!(
			!Owner.Provides.is_empty(),

			"{} provides a capability",

			Owner.Name
		);
	}

	assert!(!Ledger.Generators.is_empty(), "ledger declares generators");

	assert_eq!(Ledger.Generators.len(), 40, "ledger declares 40 generators");

	assert_eq!(
		Ledger.Generators.len(),

		LibraryMaintain::Registry::Generators().len(),

		"ledger generators equal Registry::Generators()"
	);

	let Outputs:usize =
		Ledger.Generators.iter().map(|Each| Each.Outputs.len()).sum();

	assert_eq!(Outputs, 122, "ledger declares 122 outputs");

	let Registered:usize = Ledger
		.Generators
		.iter()
		.filter(|Each| Each.Status == "Registered")
		.count();

	assert_eq!(Registered, 13, "13 Registered generators");

	let Migrated:usize = Ledger
		.Generators
		.iter()
		.filter(|Each| Each.Status == "Migrated")
		.count();

	assert_eq!(Migrated, 1, "1 Migrated generator");

	let Legacy:usize =
		Ledger.Generators.iter().filter(|Each| Each.Status == "Legacy").count();

	assert_eq!(Legacy, 26, "26 Legacy generators");

	let mut IDs:BTreeSet<String> = BTreeSet::new();

	for Row in &Ledger.Generators {
		assert!(!Row.ID.is_empty(), "generator ID is non-empty");

		assert!(IDs.insert(Row.ID.clone()), "duplicate generator: {}", Row.ID);

		assert!(
			Owners.contains(&Row.Owner),

			"{} names unknown owner {}",

			Row.ID,

			Row.Owner
		);

		assert!(
			Root.join(&Row.Source).is_file(),

			"{} source missing: {}",

			Row.ID,

			Row.Source
		);

		assert!(!Row.Inputs.is_empty(), "{} declares inputs", Row.ID);

		assert!(
			matches!(
				Row.Status.as_str(),

				"Registered" | "Migrated" | "Legacy" | "Retired"
			),

			"{} has unknown status {}",

			Row.ID,

			Row.Status
		);

		assert!(
			matches!(
				Row.Renderer.as_str(),

				"tsrs" | "Template" | "Quote" | "Serde" | "JSON" | "Raw"
			),

			"{} has unknown renderer {}",

			Row.ID,

			Row.Renderer
		);

		assert!(!Row.Version.is_empty(), "{} declares Version", Row.ID);

		assert!(!Row.Schema.is_empty(), "{} declares Schema", Row.ID);

		assert!(!Row.Regen.is_empty(), "{} declares Regen", Row.ID);

		assert!(
			matches!(
				Row.Policy.as_str(),

				"CheckedIn" | "BuildOnly" | "Mixed" | "DirectiveOnly"
			),

			"{} has unknown Policy {}",

			Row.ID,

			Row.Policy
		);

		assert_eq!(
			Row.Policy,

			LibraryMaintain::Provenance::Contract::Expected_Policy(
				&Row.Outputs
			),

			"{} Policy matches its outputs",

			Row.ID
		);

		if !Row.Certificate.is_empty() {
			assert!(
				Root.join(&Row.Certificate).is_file(),

				"{} certificate missing: {}",

				Row.ID,

				Row.Certificate
			);
		}
	}

	assert_eq!(
		Ledger.Artifacts.len(),

		41,

		"ledger declares forty-one artifact families outside the generator scans"
	);

	assert_eq!(
		Ledger.Artifacts.len(),

		LibraryMaintain::Registry::Derivations()
			.iter()
			.filter(|Each| {
				Each.Section == LibraryMaintain::Registry::Section::Artifacts
			})
			.count()
			+ LibraryMaintain::Registry::Other_Artifacts().len(),

		"ledger artifacts equal the registry artifact rows"
	);

	for Row in &Ledger.Artifacts {
		assert!(!Row.ID.is_empty(), "artifact ID is non-empty");

		assert!(
			IDs.insert(Row.ID.clone()),

			"duplicate artifact id: {}",

			Row.ID
		);

		assert!(
			Root.join(&Row.Source).is_file(),

			"{} source missing: {}",

			Row.ID,

			Row.Source
		);

		assert!(!Row.Inputs.is_empty(), "{} declares inputs", Row.ID);

		assert!(!Row.Version.is_empty(), "{} declares Version", Row.ID);

		assert!(!Row.Schema.is_empty(), "{} declares Schema", Row.ID);

		assert!(!Row.Regen.is_empty(), "{} declares Regen", Row.ID);

		assert_eq!(
			Row.Policy,

			LibraryMaintain::Provenance::Contract::Expected_Policy(
				&Row.Outputs
			),

			"{} Policy matches its outputs",

			Row.ID
		);
	}

	for ID in [
		"Maintain.Codegen.Reverse",

		"Maintain.Codegen.Services",

		"Maintain.Codegen.Sync",

		"Maintain.Codegen.Contract",

		"Maintain.Codegen.Product",

		"Maintain.Codegen.Identity",

		"Maintain.Codegen.Tier",

		"Maintain.Codegen.SwallowRules",

		"Maintain.Codegen.DirectoryFence",

		"Maintain.Codegen.Transport",

		"Maintain.Codegen.DTO",

		"Maintain.Build.Mountain.EffectClaims",

		"Maintain.Build.Mountain.TrackModel",

		"Maintain.Build.Mountain.Agent",

		"Maintain.Build.Mountain.Constants",

		"Maintain.Build.Mountain.Lifecycle",

		"Maintain.Build.Mountain.TauriConfig",

		"Maintain.Build.Mountain.EditorModel",

		"Maintain.Derive.Implementation",

		"Water.Emit.Emit",

		"Water.Emit.Cocoon",

		"Water.Emit.Vine",

		"Water.Emit.SurfaceTree",

		"Water.Emit.Summary",

		"Exchange.Catalog",

		"Exchange.Generation",
	] {
		assert!(IDs.contains(ID), "ledger is missing generator {ID}");
	}

	assert!(
		Ledger.Findings.iter().all(|Each| Each.Mode == "Report"),

		"findings are report-mode"
	);

	assert!(!Ledger.Findings.is_empty(), "tree overlaps are recorded");
}

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use LibraryMaintain::Gate;
