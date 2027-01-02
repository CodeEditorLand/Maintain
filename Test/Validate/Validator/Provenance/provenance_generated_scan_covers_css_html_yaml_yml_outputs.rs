//! # Test::Validate::Validator::Provenance::provenance_generated_scan_covers_css_html_yaml_yml_outputs: Provenance generated scan covers CSS HTML YAML and YML outputs.

/// Provenance generated scan covers CSS HTML YAML and YML outputs.
#[test]
fn provenance_generated_scan_covers_css_html_yaml_yml_outputs() {

	use Check::Provenance::Scan_Generated;

	let Fixture = Scratch("provenance-generated-text-extensions");

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Stale.css",

		"/* stale path: Element/Maintain/Codegen/Source/Contract/Facts.rs */\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Stale.html",

		"<!-- stale path: Element/Maintain/Codegen/Source/Contract/Facts.rs -->\nRetired marker: Codegen::Generator::Surface::Policy::Authored\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Stale.yaml",

		"stale: Element/Maintain/Codegen/Source/Contract/Facts.rs\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Stale.yml",

		"stale: Element/Maintain/Codegen/Source/Contract/Facts.rs\n",
	);

	let Scan = Scan_Generated(&Fixture);

	assert_eq!(Scan.Scanned, 4, "{Scan:?}");

	let Paths:Vec<&Check::Provenance::Generated_Finding> = Scan
		.Findings
		.iter()
		.filter(|Each| Each.Check == "generated-stale-path")
		.collect();

	let Markers:Vec<&Check::Provenance::Generated_Finding> = Scan
		.Findings
		.iter()
		.filter(|Each| Each.Check == "generated-stale-marker")
		.collect();

	assert_eq!(Paths.len(), 4, "{:?}", Scan.Findings);

	assert_eq!(Markers.len(), 1, "{:?}", Scan.Findings);

	for Suffix in [
		"DTO/Stale.css",

		"DTO/Stale.html",

		"DTO/Stale.yaml",

		"DTO/Stale.yml",
	] {
		assert!(
			Paths.iter().any(|Each| {
				Each.Output.ends_with(Suffix)

					&& Each
						.Detail
						.contains("Element/Maintain/Codegen/Source/Contract/Facts.rs")

					&& Each
						.Detail
						.contains("cargo run -q -p Maintain -- Codegen DTO")

						&& Each.Detail.contains("Maintain.Codegen.DTO")
			}),

			"missing stale path for {Suffix}: {:?}",

			Scan.Findings
		);
	}

	assert!(
		Markers[0].Output.ends_with("DTO/Stale.html")
			&& Markers[0]
				.Detail
				.contains("Codegen::Generator::Surface::Policy::")
			&& Markers[0]
				.Detail
				.contains("cargo run -q -p Maintain -- Codegen DTO"),

		"{:?}",

		Markers[0]
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
