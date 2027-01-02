//! # Test::Provenance::Drift::DriftVerifyWithResolvesStoreSectionCertificateRows: Drift Declaration Verify reports store-backed section inputs as missing while Verify_With resolving a certificate row verifies contribution tables and their typed section digests.

/// Drift Declaration Verify reports store-backed section inputs as missing while Verify_With resolving a certificate row verifies contribution tables and their typed section digests.
#[test]
fn DriftVerifyWithResolvesStoreSectionCertificateRows() {
	let Root = Scratch("drift-resolver");

	let Store_Path = Root.join("Target/Knowledge.redb");

	std::fs::create_dir_all(Root.join("Target")).expect("target directory");

	Rest::Fact::Upstream::Contribution::Write::Fn(
		&Store_Path,
		&serde_json::json!({
			"APIProposals":[],
			"ConfigurationKeys":[],
			"ContextKeys":[],
			"Extensions":[],
			"Scanned":0,
			"Schema":"Land.VSCodeContributions/1",
			"Skipped":0,
			"SkippedDirectories":[],
			"ViewContainers":[],
			"Views":[],
			"WorkbenchModules":[],
		}),
	)
	.expect("publish contribution fact");

	Store::Contract::Command::Write(
		&Store_Path,
		&[Store::Contract::Command::Type {
			ID: String::from("test.command"),

			Module: String::from("vs/test.ts"),

			Line: Some(1),

			SourceSHA256: None,

			Side: String::from("browser"),

			Derivation: String::from("test"),
		}],
	)
	.expect("seed command table");

	Store::Inventory::Menu::Write(&Store_Path, &[]).expect("seed menu table");

	Store::Inventory::Keybinding::Write(&Store_Path, &[])
		.expect("seed keybinding table");

	Store::Interface::ExtensionPoint::Write(&Store_Path, &[])
		.expect("seed extension-point table");

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Maintain ContributionGraph",
		"contribution-graph/1",
		"Maintain.ContributionGraph",
		"cargo run -q -p Maintain -- ContributionGraph Emit",
	);

	let Key = Hosted::Derivation::Key::Of(&[b"drift-store-section-resolver"]);

	let mut Certificate =
		Hosted::Provenance::Emit::Draft(&Generator, &Key, &[]);

	for Path in [
		"Target/Knowledge.redb#commands",
		"Target/Knowledge.redb#Upstream.Contribution",
	] {
		let Bytes =
			::Generator::Provenance::Digest::Section::Bytes::Fn(&Root, Path, None)
				.expect("known section selector")
				.expect("section bytes");

		Certificate.Inputs.push(Hosted::Certificate::DigestRow {
			Path: String::from(Path),

			Kind: String::from("File"),

			SHA256: Hosted::Digest::Bytes::Fn(&Bytes),

			Bytes: 0,

			Policy: String::new(),
		});
	}

	Certificate.Invariants = vec![Hosted::Certificate::Invariant {
		ID: String::from("ok"),

		Ok: true,

		Detail: String::from("ok"),
	}];

	let Relative = "Certificate.json";

	Write(
		&Root.join(Relative),
		&Hosted::Provenance::Emit::JSON(&Certificate)
			.expect("render certificate"),
	);

	let Declaration =
		Hosted::Derivation::Drift::Declaration::Struct::New(&Root, &Generator)
			.With_Certificate(Relative)
			.With_Fresh_Certificate(Certificate.clone());

	let Canonical = Hosted::Derivation::Drift::Declaration::Verify::Fn(&Declaration);

	assert!(
		Canonical.Findings.iter().any(|Each| {
			Each.Kind == Hosted::Derivation::Drift::Finding::Kind::Enum::CertificateProblem
				&& Each.Detail.contains("MissingInput")
		}),
		"canonical verification must report the section row as missing: {:?}",
		Canonical.Findings
	);

	let Resolved = Hosted::Derivation::Drift::Declaration::Verify_With::Fn(
		&Declaration,
		::Generator::Provenance::Digest::Certificate::Resolve_Certificate_Row::Fn(
			&Certificate,
			&Root,
		),
	);

	assert!(
		Resolved.Is_Fresh(),
		"shared resolver must verify store-backed certificate rows: {:?}",
		Resolved.Findings
	);

	// Negative control: when the contribution fact is absent from the store,
	// the shared resolver surfaces the owning store error as UnreadableInput
	// instead of silently classifying the section row as a missing file.
	let Absent = Scratch("drift-resolver-absent");

	let Absent_Store = Absent.join("Target/Knowledge.redb");

	std::fs::create_dir_all(Absent.join("Target")).expect("target directory");

	Store::Contract::Command::Write(
		&Absent_Store,
		&[Store::Contract::Command::Type {
			ID: String::from("test.command"),

			Module: String::from("vs/test.ts"),

			Line: Some(1),

			SourceSHA256: None,

			Side: String::from("browser"),

			Derivation: String::from("test"),
		}],
	)
	.expect("seed command table");

	Store::Inventory::Menu::Write(&Absent_Store, &[]).expect("seed menu table");

	Store::Inventory::Keybinding::Write(&Absent_Store, &[])
		.expect("seed keybinding table");

	Store::Interface::ExtensionPoint::Write(&Absent_Store, &[])
		.expect("seed extension-point table");

	Write(
		&Absent.join(Relative),
		&Hosted::Provenance::Emit::JSON(&Certificate)
			.expect("render certificate"),
	);

	let Absent_Declaration =
		Hosted::Derivation::Drift::Declaration::Struct::New(&Absent, &Generator)
			.With_Certificate(Relative)
			.With_Fresh_Certificate(Certificate.clone());

	let Absent_Resolved = Hosted::Derivation::Drift::Declaration::Verify_With::Fn(
		&Absent_Declaration,
		::Generator::Provenance::Digest::Certificate::Resolve_Certificate_Row::Fn(
			&Certificate,
			&Absent,
		),
	);

	assert!(
		Absent_Resolved.Findings.iter().any(|Each| {
			Each.Kind == Hosted::Derivation::Drift::Finding::Kind::Enum::CertificateProblem
				&& Each.Detail.contains("UnreadableInput")
				&& Each.Detail.contains("contribution fact is absent")
		}),
		"absent contribution facts must surface as an explicit resolver error: {:?}",
		Absent_Resolved.Findings
	);

	let _ = std::fs::remove_dir_all(&Absent);

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::Support::Ledger::Scratch::Fn as Scratch;
use crate::Support::Ledger::Write::Fn as Write;
