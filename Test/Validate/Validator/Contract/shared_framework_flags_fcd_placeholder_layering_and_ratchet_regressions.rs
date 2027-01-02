//! # Test::Validate::Validator::Contract::shared_framework_flags_fcd_placeholder_layering_and_ratchet_regressions: Shared framework flags FCD placeholder layering and ratchet regressions.

/// Shared framework flags FCD placeholder layering and ratchet regressions.
#[test]
fn shared_framework_flags_fcd_placeholder_layering_and_ratchet_regressions() {

	use Check::Shared_Framework::{Baseline_Relative, Run};

	let Fixture = Scratch("shared-framework");

	Write_Fixture(&Fixture, Baseline_Relative, &Shared_Framework_Baseline(&[]));

	Write_Fixture(
		&Fixture,

		"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Table/Payload_Table.rs",

		"pub(crate) const Disabled:&[&str] = &[\"PartZIndex\"];\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Leak.rs",

		"pub fn Leak() {\n\tlet _ = reqwest::Client::new();\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Ignored.rs",

		"#[cfg(test)]\nmod Test {\n\tfn Leak() {\n\t\tlet _ = reqwest::Client::new();\n\t}\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Leak_Test.rs",

		"pub fn Leak() {\n\tlet _ = reqwest::Client::new();\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Note.md",

		"Legacy data lives in ~/.fcd/cache.\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Sample/Cargo.toml",

		"[package]\nname = \"Sample\"\n\n[dependencies]\nCommon = { path = \"Element/Common\" }\n",
	);

	Write_Fixture(
		&Fixture,

		"Cargo.toml",

		"[workspace]\nmembers = []\n\n[workspace.dependencies]\nCommon = { path = \"Element/Common\" }\n",
	);

	Write_Fixture(&Fixture, "Element/Sample/package.json", "{\n");

	Write_Fixture(
		&Fixture,

		".config/land/generated/Sample/Out.ts",

		"export const Out = 1; // TODO placeholder\n",
	);

	let Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Errors.iter().any(|Each| {
			Each.contains(".fcd reintroduced")

				&& Each.contains("Element/Sample/Source/Note.md:1")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("ratchet reqwest_client_new regressed")

				&& Each.contains("1 occurrence(s) > baseline 0")

				&& Each.contains("Element/Sample/Source/Leak.rs:2")
		}),

		"{Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| {
			Each.contains("Ignored.rs") || Each.contains("Leak_Test.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Substrate -> Element dependency")

				&& Each.contains("Substrate/Sample/Cargo.toml")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("invalid JSON manifest")

				&& Each.contains("Element/Sample/package.json")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("placeholder in generated artifact")

				&& Each.contains(".config/land/generated/Sample/Out.ts")
		}),

		"{Errors:?}"
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check
					== "PartZIndex remains in the disabled payload rewrite list"
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "ratchet hex_outside_hosted unchanged (0)"
		}),

		"{:?}",

		Outcome.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
use crate::Support::Fixture::Shared_Framework_Baseline::Fn as Shared_Framework_Baseline;
