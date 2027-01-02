//! # Test::Codegen::DTOGenerator::Domain: the DTO projection runs through the shared derivation machine.

/// The DTO domain renders the same artifacts as the legacy renderers, includes
/// the compact codec runtime module and the compatibility barrel, stamps a
/// canonical certificate equal to the engine certificate, round-trips its
/// encoded output, reuses the memory memo and reports the committed tree fresh.
#[test]
fn DTO_Domain_Derives_Certified_Artifacts_And_Reuses_Memory_Cache() {
	let Root = crate::Support::RepoRoot::Fn();

	let Input = DTO::Input::New(Root.clone());

	let Machine = Hosted::Derivation::Machine::New();

	let First =
		Machine.Derive::<DTO::Domain>(&Input).expect("derive DTO domain");

	assert_eq!(First.Cache, Hosted::Derivation::Cache::Computed);

	assert_eq!(First.Value.Families, 26);

	assert_eq!(First.Value.Items, 207);

	assert_eq!(First.Value.Artifacts.len(), 74);

	assert!(
		First.Value.Artifacts.iter().any(|Each| {
			Each.Relative.as_str()
				== ::CodegenContract::Contract::Render::TypeScript_Runtime_Path::Const
		}),
		"DTO artifacts include the compact codec runtime module {}",
		::CodegenContract::Contract::Render::TypeScript_Runtime_Path::Const
	);

	assert!(
		First.Value.Artifacts.iter().any(|Each| {
			Each.Relative.as_str()
				== ::CodegenContract::Contract::Render::TypeScript_Path::Const
		}),
		"DTO artifacts include the cross-language compatibility barrel {}",
		::CodegenContract::Contract::Render::TypeScript_Path::Const
	);

	assert!(First.Key.Is_Canonical());

	assert_eq!(First.Key, First.Input);

	let Parsed = Hosted::Certificate::Parse(&First.Value.Certificate)
		.expect("canonical DTO certificate");

	assert_eq!(Parsed, First.Certificate);

	assert_eq!(Parsed.Key, First.Key);

	assert!(
		Hosted::Certificate::Verify(&Parsed).is_empty(),
		"DTO certificate verifies: {:?}",
		Hosted::Certificate::Verify(&Parsed)
	);

	assert!(
		::Generator::Provenance::Digest::Certificate::Fresh_Certificate::Fn(&Parsed, &Root)
			.is_empty(),
		"DTO certificate is fresh: {:?}",
		::Generator::Provenance::Digest::Certificate::Fresh_Certificate::Fn(&Parsed, &Root)
	);

	let Encoded =
		<DTO::Domain as Hosted::Derivation::Domain>::Encode(&First.Value)
			.expect("encode DTO output");

	assert_eq!(
		<DTO::Domain as Hosted::Derivation::Domain>::Decode(&Encoded)
			.expect("decode DTO output"),
		First.Value
	);

	assert!(
		<DTO::Domain as Hosted::Derivation::Domain>::Decode(b"not json")
			.is_none()
	);

	let Second =
		Machine.Derive::<DTO::Domain>(&Input).expect("cached DTO derive");

	assert_eq!(Second.Cache, Hosted::Derivation::Cache::Memory);

	assert_eq!(Second.Key, First.Key);

	let Rows = Machine.Check::<DTO::Domain>(&Input).expect("check DTO domain");

	let Stale: Vec<&std::path::Path> = Rows
		.iter()
		.filter(|Each| Each.Changed)
		.map(|Each| Each.Path.as_path())
		.collect();

	assert!(
		Stale.is_empty(),
		"generated DTO outputs differ from a fresh derivation; run `Maintain \
		 Codegen DTO`: {Stale:?}"
	);
}

use ::CodegenDTO::Derivation::DTO;

/// The SCM provider additions and the QuickPick live-controller fields are
/// derived from the Rust serde attributes, and the aliases are retained on the
/// typed field model for the contract validator.
#[test]
fn SCM_And_QuickPick_Wire_Fields_Are_Derived() {
	let Root = crate::Support::RepoRoot::Fn();

	let Project = DeriveDTO::DTO::Derive::Surface::Fn::Fn(&Root)
		.expect("derived DTO project");

	let SCM = Project
		.Families
		.iter()
		.find(|Each| Each.Name == "SourceControlManagement")
		.expect("SourceControlManagement family");

	for Item_Name in ["Provider_Struct", "Create_Struct"] {
		let Item = SCM
			.Items
			.iter()
			.find(|Each| Each.Name == Item_Name)
			.unwrap_or_else(|| panic!("missing {Item_Name}"));

		for Wire in ["parentHandle", "iconPath", "inputBoxDocumentUri"] {
			let Field = Item
				.Fields
				.iter()
				.find(|Each| Each.Wire_Name == Wire)
				.unwrap_or_else(|| panic!("{Item_Name} lacks {Wire}"));

			assert!(Field.Optional, "{Item_Name}.{Wire} is optional");

			assert!(!Field.Nullable, "{Item_Name}.{Wire} is not nullable");
		}

		assert!(
			Item.Fields
				.iter()
				.find(|Each| Each.Wire_Name == "inputBoxDocumentUri")
				.expect("inputBoxDocumentUri field")
				.Aliases
				.iter()
				.any(|Each| Each == "inputBoxDocumentURI"),
			"{Item_Name} keeps the inputBoxDocumentURI deserialisation alias"
		);
	}

	let Window = Project
		.Families
		.iter()
		.find(|Each| Each.Name == "Window")
		.expect("Window family");

	let QuickPick = Window
		.Items
		.iter()
		.find(|Each| Each.Name == "Session_QuickPickSession_Struct")
		.expect("QuickPickSession item");

	for Wire in ["valueSelection", "busy"] {
		assert!(
			QuickPick
				.Fields
				.iter()
				.find(|Each| Each.Wire_Name == Wire)
				.unwrap_or_else(|| panic!("QuickPickSession lacks {Wire}"))
				.Optional,
			"QuickPickSession.{Wire} is optional"
		);
	}

	let Sky =
		std::fs::read_to_string(Root.join(
			"Element/Sky/Source/Generated/DTO/SourceControlManagement.d.ts",
		))
		.expect("generated SCM declaration");

	for Needle in [
		"parentHandle?: number;",
		"iconPath?: unknown;",
		"inputBoxDocumentUri?: unknown;",
	] {
		assert!(Sky.contains(Needle), "SCM declaration lacks `{Needle}`");
	}

	let Window_Sky = std::fs::read_to_string(
		Root.join("Element/Sky/Source/Generated/DTO/Window.d.ts"),
	)
	.expect("generated Window declaration");

	assert!(Window_Sky.contains("valueSelection?: [number, number];"));

	assert!(Window_Sky.contains("busy?: boolean;"));
}
