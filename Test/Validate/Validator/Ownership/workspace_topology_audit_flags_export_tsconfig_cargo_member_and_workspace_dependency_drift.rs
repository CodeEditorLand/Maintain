//! # Test::Validate::Validator::Ownership::workspace_topology_audit_flags_export_tsconfig_cargo_member_and_workspace_dependency_drift: Workspace topology audit flags export tsconfig Cargo member and workspace dependency drift.

/// Workspace topology audit flags export tsconfig Cargo member and workspace dependency drift.
#[test]
fn workspace_topology_audit_flags_export_tsconfig_cargo_member_and_workspace_dependency_drift()

 {

	use ::WorkspaceTopology::{
		Check as Topology_Check,
		Collect as Topology_Collect,
		Contract as Topology_Contract,
		Model as Topology_Model,
		Owner as Topology_Owner,
	};

	let Fixture = Scratch("workspace-topology-drift");

	let Package_Spec = Topology_Owner::Packages
		.iter()
		.find(|Each| Each.Key == "Common")
		.expect("Common package declaration");

	let Export_Spec = Topology_Owner::Exports
		.iter()
		.find(|Each| Each.Package == "Common")
		.expect("Common export declaration");

	let Export = Topology_Model::Export_Rule {
		Package:Export_Spec.Package.to_string(),

		Subpath:Export_Spec.Subpath.to_string(),

		Types:Export_Spec.Types.to_string(),

		Default:Export_Spec.Default.to_string(),
	};

	let mut Map = Topology_Model::Map {
		Schema:Topology_Contract::Schema.to_string(),

		Generator:Topology_Contract::Generator.to_string(),

		Packages:vec![Topology_Model::Package {
			Key:Package_Spec.Key.to_string(),

			Name:Package_Spec.Name.to_string(),

			Version:Package_Spec.Version.to_string(),

			Directory:Package_Spec.Directory.to_string(),

			Manifest:Package_Spec.Manifest.to_string(),

			Private:Package_Spec.Private,
		}],

		Exports:vec![Export],

		Dependencies:Vec::new(),

		Pins:Vec::new(),

		Tsconfig_Paths:vec![Topology_Model::Tsconfig_Path {
			File:String::from("Element/Common/tsconfig.json"),

			Specifier:String::from("@common/*"),

			Target:String::from("./TypeScript/*"),
		}],

		Source_Aliases:Vec::new(),

		Crates:Vec::new(),

		Workspace_Dependencies:Vec::new(),

		Crate_Edges:Vec::new(),

		Findings:Vec::new(),
	};

	Write_Fixture(
		&Fixture,

		"Element/Common/package.json",

		"{\"name\":\"@codeeditorland/common\",\"exports\":{}}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Common/tsconfig.json",

		"{\"compilerOptions\":{\"paths\":{}}}\n",
	);

	Write_Fixture(
		&Fixture,

		"Cargo.toml",

		"[workspace]\nmembers = [\"Element/Ghost\"]\n\n[workspace.dependencies]\nGhost = { path = \"Element/Ghost\" }\n",
	);

	Topology_Collect::Audit(&Fixture, &mut Map);

	assert_eq!(
		Map.Finding_Count(Topology_Contract::Finding_Export_Drift),

		1,

		"{:?}",

		Map.Findings
	);

	assert_eq!(
		Map.Finding_Count(Topology_Contract::Finding_Tsconfig_Paths_Drift),

		1,

		"{:?}",

		Map.Findings
	);

	assert_eq!(
		Map.Finding_Count(Topology_Contract::Finding_Cargo_Members_Drift),

		1,

		"{:?}",

		Map.Findings
	);

	assert_eq!(
		Map.Finding_Count(
			Topology_Contract::Finding_Cargo_Workspace_Dependency_Drift
		),

		1,

		"{:?}",

		Map.Findings
	);

	assert_eq!(Map.Findings.len(), 4, "{:?}", Map.Findings);

	assert!(
		Map.Findings.iter().any(|Each| {
			Each.Kind == Topology_Contract::Finding_Export_Drift
				&& Each.Detail.contains(Topology_Contract::Regen_Command)
		}),

		"{:?}",

		Map.Findings
	);

	assert!(
		Map.Findings.iter().any(|Each| {
			Each.Kind == Topology_Contract::Finding_Tsconfig_Paths_Drift
				&& Each.Detail.contains(Topology_Contract::Regen_Command)
		}),

		"{:?}",

		Map.Findings
	);

	assert!(
		Map.Findings.iter().any(|Each| {
			Each.Kind == Topology_Contract::Finding_Cargo_Members_Drift
				&& Each.Detail.contains("extra=[Element/Ghost]")

				&& Each.Detail.contains(Topology_Contract::Regen_Command)
		}),

		"{:?}",

		Map.Findings
	);

	assert!(
		Map.Findings.iter().any(|Each| {
			Each.Kind
				== Topology_Contract::Finding_Cargo_Workspace_Dependency_Drift
				&& Each.Detail.contains(
					"unexpected internal workspace dependency `Ghost`",
				)
		}),

		"{:?}",

		Map.Findings
	);

	assert!(Topology_Check::Fn(&Fixture).is_err());

	let _ = std::fs::remove_dir_all(&Fixture);
}

use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
