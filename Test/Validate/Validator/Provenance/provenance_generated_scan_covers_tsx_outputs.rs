//! # Test::Validate::Validator::Provenance::provenance_generated_scan_covers_tsx_outputs: Provenance generated scan covers TSX outputs.

/// Provenance generated scan covers TSX outputs.
#[test]
fn provenance_generated_scan_covers_tsx_outputs() {

	use Check::Provenance::Scan_Generated;

	let Fixture = Scratch("provenance-generated-tsx-outputs");

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Stale.tsx",

		"// stale path: Element/Maintain/Codegen/Source/Contract/Facts.rs\n// Retired marker: Codegen::Generator::Surface::Policy::Authored\nexport const Value = 1;\n",
	);

	let Scan = Scan_Generated(&Fixture);

	assert_eq!(Scan.Scanned, 1, "{Scan:?}");

	assert_eq!(Scan.Findings.len(), 2, "{:?}", Scan.Findings);

	let Path = Scan
		.Findings
		.iter()
		.find(|Each| Each.Check == "generated-stale-path")
		.expect("tsx stale path");

	assert!(Path.Output.ends_with("DTO/Stale.tsx"), "{:?}", Path);

	assert!(
		Path
			.Detail
			.contains("Element/Maintain/Codegen/Source/Contract/Facts.rs"),

		"{:?}",

		Path
	);

	assert!(
		Path.Detail
			.contains("cargo run -q -p Maintain -- Codegen DTO"),

		"{:?}",

		Path
	);

	let Marker = Scan
		.Findings
		.iter()
		.find(|Each| Each.Check == "generated-stale-marker")
		.expect("tsx retired marker");

	assert!(Marker.Output.ends_with("DTO/Stale.tsx"), "{:?}", Marker);

	assert!(
		Marker
			.Detail
			.contains("Codegen::Generator::Surface::Policy::"),

		"{:?}",

		Marker
	);

	assert!(
		Marker
			.Detail
			.contains("cargo run -q -p Maintain -- Codegen DTO"),

		"{:?}",

		Marker
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
