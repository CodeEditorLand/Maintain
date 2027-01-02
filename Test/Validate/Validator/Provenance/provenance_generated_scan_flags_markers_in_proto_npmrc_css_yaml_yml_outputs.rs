//! # Test::Validate::Validator::Provenance::provenance_generated_scan_flags_markers_in_proto_npmrc_css_yaml_yml_outputs: Provenance generated scan flags markers in proto npmrc CSS YAML and YML outputs.

/// Provenance generated scan flags markers in proto npmrc CSS YAML and YML
/// outputs.
#[test]
fn provenance_generated_scan_flags_markers_in_proto_npmrc_css_yaml_yml_outputs()
{
	use Check::Provenance::Scan_Generated;

	let Fixture = Scratch("provenance-generated-more-extension-markers");

	Write_Fixture(
		&Fixture,
		"Element/Vine/Configuration/Generated/Protocol.proto",
		"syntax = \"proto3\";\n// Retired marker: Codegen::Generator::Surface::Policy::Authored\n// Current: CodegenTransport::Output::Transport::SurfaceDescriptor::Policy::Authored\n",
	);

	Write_Fixture(
		&Fixture,
		".npmrc",
		"# Retired marker: Maintain::Codegen::Generator::Services::Record::Manifest\n# Current: CodegenServices::Services::Record::Manifest\n",
	);

	Write_Fixture(
		&Fixture,
		"Element/Sky/Source/Generated/DTO/Stale.css",
		"/* Retired marker: Codegen::Generator::Surface::Policy::Authored */\n/* Current: CodegenTransport::Output::Transport::SurfaceDescriptor::Policy::Authored */\n",
	);

	Write_Fixture(
		&Fixture,
		"Element/Sky/Source/Generated/DTO/Stale.yaml",
		"retired: Codegen::Generator::Surface::Policy::Authored\ncurrent: CodegenTransport::Output::Transport::SurfaceDescriptor::Policy::Authored\n",
	);

	Write_Fixture(
		&Fixture,
		"Element/Sky/Source/Generated/DTO/Stale.yml",
		"retired: Codegen::Generator::Surface::Policy::Authored\ncurrent: CodegenTransport::Output::Transport::SurfaceDescriptor::Policy::Authored\n",
	);

	let Scan = Scan_Generated(&Fixture);

	assert_eq!(Scan.Scanned, 5, "{Scan:?}");

	assert_eq!(Scan.Findings.len(), 5, "{:?}", Scan.Findings);

	assert!(
		!Scan.Findings.iter().any(|Each| Each.Check == "generated-stale-path"),
		"{:?}",
		Scan.Findings
	);

	fn Find<'a>(
		Scan: &'a Check::Provenance::Generated_Scan,

		Suffix: &str,
	) -> &'a Check::Provenance::Generated_Finding {
		Scan.Findings
			.iter()
			.find(|Each| Each.Output.ends_with(Suffix))
			.unwrap_or_else(|| panic!("missing {Suffix}: {:?}", Scan.Findings))
	}

	let Proto = Find(&Scan, "Generated/Protocol.proto");

	assert!(
		Proto.Detail.contains("Codegen::Generator::Surface::Policy::"),
		"{:?}",
		Proto
	);

	assert!(!Proto.Detail.contains("CodegenSurface::"), "{:?}", Proto);

	assert!(
		Proto.Detail.contains("cargo run -q -p Maintain -- Codegen Protocol"),
		"{:?}",
		Proto
	);

	assert!(Proto.Detail.contains("Maintain.Codegen.Protocol"), "{:?}", Proto);

	let Npmrc = Find(&Scan, ".npmrc");

	assert!(Npmrc.Detail.contains("Maintain::Codegen::"), "{:?}", Npmrc);

	assert!(
		Npmrc.Detail.contains("Codegen::Generator::Services::Record::Manifest"),
		"{:?}",
		Npmrc
	);

	assert!(!Npmrc.Detail.contains("CodegenServices::"), "{:?}", Npmrc);

	assert!(
		Npmrc.Detail.contains("cargo run -q -p Maintain -- Template"),
		"{:?}",
		Npmrc
	);

	assert!(Npmrc.Detail.contains("Maintain.Template"), "{:?}", Npmrc);

	for Suffix in ["DTO/Stale.css", "DTO/Stale.yaml", "DTO/Stale.yml"] {
		let Each = Find(&Scan, Suffix);

		assert!(
			Each.Detail.contains("Codegen::Generator::Surface::Policy::"),
			"{:?}",
			Each
		);

		assert!(!Each.Detail.contains("CodegenSurface::"), "{:?}", Each);

		assert!(
			Each.Detail.contains("cargo run -q -p Maintain -- Codegen DTO"),
			"{:?}",
			Each
		);

		assert!(Each.Detail.contains("Maintain.Codegen.DTO"), "{:?}", Each);
	}

	assert_eq!(
		Scan.Regen_Commands(),
		vec![
			"cargo run -q -p Maintain -- Template",
			"cargo run -q -p Maintain -- Codegen DTO",
			"cargo run -q -p Maintain -- Codegen Protocol",
		],
		"{:?}",
		Scan.Findings
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::{
	Scratch::Fn as Scratch,
	Write_Fixture::Fn as Write_Fixture,
};
