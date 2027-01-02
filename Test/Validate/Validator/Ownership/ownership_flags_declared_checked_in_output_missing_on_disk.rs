//! # Test::Validate::Validator::Ownership::ownership_flags_declared_checked_in_output_missing_on_disk: Ownership flags declared checked in output missing on disk.

/// Ownership flags declared checked in output missing on disk.
#[test]
fn ownership_flags_declared_checked_in_output_missing_on_disk() {
	use LibraryMaintain::Ownership::{
		Check as Ownership_Check,
		Contract as Ownership_Contract,
	};

	let Fixture = Scratch("ownership-missing");

	let Ledger = LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		Schema: String::from("Land.Generation/1"),

		Generators: vec![
			LibraryMaintain::Registry::Ledger::Row::LedgerRowRow {
				ID: String::from("Maintain.Test.Missing"),

				Owner: String::from("Maintain"),

				Producer: String::from("Maintain Test"),

				Source: String::from(
					"Element/Maintain/Configuration/Source/Generator.rs",
				),

				Version: String::from("1"),

				Schema: String::from("Land.Test/1"),

				Regen: String::from("cargo run -q -p Maintain -- Test"),

				Policy: String::from("CheckedIn"),

				CertificatePolicy: String::from("GateOnly"),

				Status: String::from("Registered"),

				Model: String::from("test"),

				Inputs: vec![String::from(
					"Element/Maintain/Configuration/Source/Registry.rs",
				)],

				Outputs: vec![String::from(
					"Element/Sky/Source/Generated/Missing.ts",
				)],

				Renderer: String::from("Raw"),

				Effect: String::from("test"),

				Gate: String::from("Test"),

				..Default::default()
			},
		],

		..Default::default()
	};

	Write_Fixture(
		&Fixture,
		"Element/Maintain/Configuration/Source/Generator.rs",
		"pub fn Run() {}\n",
	);

	let Findings = Ownership_Check::Findings_From(&Fixture, &Ledger)
		.expect("ownership findings");

	assert!(
		Findings.iter().any(|Each| {
			Each.Kind == Ownership_Contract::Finding_Missing_Artifact
				&& Each.Path == "Element/Sky/Source/Generated/Missing.ts"
				&& Each.Producer == "Maintain.Test.Missing"
				&& Each.Detail.contains(
					"declared checked-in output is missing; regenerate with \
					 `cargo run -q -p Maintain -- Test`",
				)
		}),
		"{Findings:?}"
	);

	assert!(
		Ownership_Check::Fn_From(&Fixture, &Ledger)
			.expect_err("missing declared output must block")
			.contains("MissingArtifact")
	);

	Write_Fixture(
		&Fixture,
		"Element/Sky/Source/Generated/Missing.ts",
		"export const Missing = 1;\n",
	);

	let After = Ownership_Check::Findings_From(&Fixture, &Ledger)
		.expect("ownership findings after write");

	assert!(
		!After.iter().any(|Each| {
			Each.Kind == Ownership_Contract::Finding_Missing_Artifact
				&& Each.Path == "Element/Sky/Source/Generated/Missing.ts"
		}),
		"{After:?}"
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::{
	Scratch::Fn as Scratch,
	Write_Fixture::Fn as Write_Fixture,
};
