//! # Test::Provenance::Manifest::ManifestCoversEveryLedgerRow: the checked-in manifest is built from every non-retired generator and every declared artifact row, with real metadata and canonical digests.

/// The checked-in manifest is built from every non-retired generator and every declared artifact row, with real metadata and canonical digests.
#[test]
fn ManifestCoversEveryLedgerRow() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.parent()
		.expect("Element directory")
		.parent()
		.expect("Land root")
		.to_path_buf();

	let Ledger = LibraryMaintain::Registry::Ledger::Fn();

	let Manifest = Provenance::Manifest::Build_From(&Root, &Ledger)
		.expect("provenance manifest");

	assert_eq!(Manifest.Schema, "Land.Provenance/1");

	assert_eq!(Manifest.Digest, "sha256");

	let Live = Ledger
		.Generators
		.iter()
		.filter(|Each| Each.Status != "Retired")
		.count();

	assert_eq!(Manifest.Generators.len(), Live);

	assert_eq!(Manifest.Artifacts.len(), Ledger.Artifacts.len());

	for Each in Manifest.Generators.iter().chain(Manifest.Artifacts.iter()) {
		assert!(!Each.ID.is_empty(), "entry id");

		assert!(!Each.Producer.is_empty(), "{} producer", Each.ID);

		assert!(!Each.Version.is_empty(), "{} version", Each.ID);

		assert!(!Each.Schema.is_empty(), "{} schema", Each.ID);

		assert!(!Each.Regen.is_empty(), "{} regen", Each.ID);

		assert!(
			::Generator::Provenance::Contract::Policy_Allowed(&Each.Policy),
			"{} policy {}",
			Each.ID,
			Each.Policy
		);

		for Row in Each.Inputs.iter().chain(Each.Outputs.iter()) {
			if Row.Kind == "Symbolic" || Row.Kind == "Missing" {
				assert!(
					Row.SHA256.is_empty(),
					"{} has no invented digest",
					Each.ID
				);
			} else {
				assert_eq!(
					Row.SHA256.len(),
					64,
					"{} {} is a SHA-256 hex digest",
					Each.ID,
					Row.Path
				);

				assert!(
					Row.SHA256.chars().all(|Each| {
						Each.is_ascii_hexdigit() && !Each.is_ascii_uppercase()
					}),
					"{} {} lowercase hex",
					Each.ID,
					Row.Path
				);
			}
		}
	}

	for ID in [
		"Maintain.Derive.FactKeys",
		"Maintain.KnowledgeDCE",
		"Maintain.Template",
		"Maintain.Tools.TauriSurface",
		"Maintain.FeatureMatrix",
		"Rest.Fact.TauriConfig",
		"Maintain.ContributionGraph",
		"Maintain.ServiceGraph",
		"Store.Freeze.Platform",
		"tools.build-config",
		"tools.nls",
		"Maintain.Provenance",
		"Maintain.RestFacts",
		"Maintain.Conformance",
		"Maintain.LanguageAssociations",
		"Maintain.AssetTables",
		"Maintain.CommandWire",
		"Maintain.ReactorDescriptors",
		"Maintain.TestBuildContract",
	] {
		assert!(
			Manifest.Artifacts.iter().any(|Each| Each.ID == ID),
			"artifact family {ID} is covered"
		);
	}

	assert!(
		Manifest
			.Generators
			.iter()
			.any(|Each| Each.ID == "Maintain.Codegen.DTO"),
		"scanned generator Maintain.Codegen.DTO is covered by the catalog projection"
	);
}

use std::path::Path;

use LibraryMaintain::Provenance;
