//! # WorkspaceTopology::Tests: pure splice/manifest-render tests and the checked-in drift proof
//!
//! ## Contract
//!
//! - Pure tests construct values directly and never write `Target` or any
//!   repository file.
//! - `Projections_Match_Checked_In_Manifests_And_Aliases` is the drift proof:
//!   it collects the topology of the checked-in repository, requires zero
//!   findings, requires every owned manifest/alias section to match its
//!   checked-in bytes, and requires crate discovery to see the known workspace
//!   members and internal edges.
//!
//! ## Limits
//!
//! - The drift proof reads the repository; it never repairs it (`Emit::Fn` owns
//!   repairs). Under the build hold it is compiled and parse-checked, not
//!   executed.

fn Repository_Root() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.parent()
		.and_then(Path::parent)
		.and_then(Path::parent)
		.expect("WorkspaceTopology lives three directories below the Land root")
		.to_path_buf()
}

#[test]
fn Relative_Path_Resolves_Source_Alias_Targets() {
	assert_eq!(
		super::Splice::Relative_Path(
			"Element/Sky",
			"Element/Common/TypeScript/Generated",
		),
		"../Common/TypeScript/Generated"
	);

	assert_eq!(
		super::Splice::Relative_Path(
			"Element/Cocoon",
			"Element/Common/TypeScript/Function",
		),
		"../Common/TypeScript/Function"
	);

	assert_eq!(
		super::Splice::Relative_Path("Element/Wind", "Element/Wind/Source"),
		"Source"
	);
}

#[test]
fn Splice_Replaces_Nested_JSON_Member_And_Keeps_External_Entries() {
	let Replaced = super::Splice::Replace_Member(
		"{\n\t\"name\": \"@codeeditorland/sky\",\n\t\"dependencies\": {\n\t\t\"external\": \"1.2.3\",\n\t\t\"@codeeditorland/common\": \"0.0.1\"\n\t},\n\t\"compilerOptions\": {\n\t\t\"paths\": {\n\t\t\t\"@Old/*\": [\"./Old/*\"]\n\t\t},\n\t\t\"strict\": true\n\t}\n}\n",

		&["compilerOptions", "paths"],

		"{\n\t\t\t\"@New/*\": [\"./New/*\"]\n\t\t}",
	)
	.expect("replace nested member");

	assert!(Replaced.contains("\"external\": \"1.2.3\""), "{Replaced}");

	assert!(
		Replaced.contains("\"@codeeditorland/common\": \"0.0.1\""),
		"{Replaced}"
	);

	assert!(Replaced.contains("\"strict\": true"), "{Replaced}");

	assert!(Replaced.contains("\"@New/*\": [\"./New/*\"]"), "{Replaced}");

	assert!(!Replaced.contains("@Old/*"), "{Replaced}");

	let Parsed:serde_json::Value =
		serde_json::from_str(&Replaced).expect("spliced document parses");

	assert_eq!(
		Parsed["compilerOptions"]["paths"]["@New/*"][0],
		serde_json::json!("./New/*")
	);

	assert_eq!(Parsed["dependencies"]["external"], serde_json::json!("1.2.3"));
}

#[test]
fn Splice_Inserts_Missing_Dependency_Member_Into_Existing_Group() {
	let Inserted = super::Splice::Insert_Member(
		"{\n\t\"name\": \"@codeeditorland/worker\",\n\t\"dependencies\": {\n\t\t\"external\": \"1.2.3\"\n\t}\n}\n",

		&["dependencies"],

		"@codeeditorland/rest",

		"\"0.0.1\"",

		2,
	)
	.expect("insert dependency");

	let Parsed:serde_json::Value =
		serde_json::from_str(&Inserted).expect("inserted document parses");

	assert_eq!(
		Parsed["dependencies"]["@codeeditorland/rest"],
		serde_json::json!("0.0.1")
	);

	assert_eq!(Parsed["dependencies"]["external"], serde_json::json!("1.2.3"));
}

#[test]
fn Splice_Extracts_And_Replaces_Marked_Alias_Block() {
	let Text = "const Config = {\n\talias: {\n\t\t// <workspace-topology:alias:begin> generated\n\t\t\"@Old\": Old,\n\t\t// <workspace-topology:alias:end>\n\t},\n};\n";

	assert_eq!(
		super::Splice::Extract_Block(
			Text,
			super::Contract::Alias_Begin,
			super::Contract::Alias_End,
		)
		.expect("extract block")
		.expect("marked block present"),
		"\t\t\"@Old\": Old,\n"
	);

	let Replaced = super::Splice::Replace_Block(
		Text,
		super::Contract::Alias_Begin,
		super::Contract::Alias_End,
		"\t\t\"@New\": New,\n",
	)
	.expect("replace block")
	.expect("marked block present");

	assert!(Replaced.contains("\"@New\": New,"), "{Replaced}");

	assert!(!Replaced.contains("@Old"), "{Replaced}");

	assert!(
		Replaced.contains("// <workspace-topology:alias:begin>"),
		"{Replaced}"
	);

	assert!(
		Replaced.contains("// <workspace-topology:alias:end>"),
		"{Replaced}"
	);

	assert!(
		super::Splice::Extract_Block(
			"const Config = {};\n",
			super::Contract::Alias_Begin,
			super::Contract::Alias_End,
		)
		.expect("missing block is not an error")
		.is_none()
	);

	assert!(
		super::Splice::Extract_Block(
			"// <workspace-topology:alias:begin>\n\"@Unterminated\": X,\n",
			super::Contract::Alias_Begin,
			super::Contract::Alias_End,
		)
		.is_err()
	);
}

#[test]
fn Owner_Declarations_Are_Internally_Consistent() {
	let Package_Keys:BBTreeSet<&str> =
		super::Owner::Packages.iter().map(|Each| Each.Key).collect();

	assert_eq!(Package_Keys.len(), super::Owner::Packages.len());

	for Dependency in super::Owner::Dependencies {
		assert!(
			Package_Keys.contains(Dependency.Package),
			"dependency owner `{}` is not a package",
			Dependency.Package
		);

		assert!(
			Package_Keys.contains(Dependency.Target),
			"dependency target `{}` is not a package",
			Dependency.Target
		);
	}

	for Pin in super::Owner::External_Pins {
		assert!(
			Package_Keys.contains(Pin.Package),
			"pin owner `{}` is not a package",
			Pin.Package
		);
	}

	let Mut_Export_Keys:BBTreeSet<(&str, &str)> = super::Owner::Exports
		.iter()
		.map(|Each| (Each.Package, Each.Subpath))
		.collect();

	assert_eq!(Mut_Export_Keys.len(), super::Owner::Exports.len());

}

#[test]
fn Projections_Match_Checked_In_Manifests_And_Aliases() {
	let Root = Repository_Root();

	let Map = super::Collect::Build(&Root).expect("collect workspace topology");

	assert!(
		Map.Findings.is_empty(),
		"workspace topology drift findings: {:?}",
		Map.Findings
	);

	let Stale = super::Emit::Check(&Root).expect("check owned files");

	assert!(
		Stale.is_empty(),
		"workspace topology files are stale: {Stale:?}; regenerate with `{}`",
		super::Contract::Regen_Command
	);

	assert!(
		super::Check::Findings(&Root)
			.expect("collect drift findings")
			.is_empty()
	);

	assert!(
		super::Check::Fn(&Root).is_ok(),
		"workspace topology gate reported drift"
	);
}

#[test]
fn Discovered_Crates_Expose_Internal_Members_And_Edges() {
	let Root = Repository_Root();

	let Map = super::Collect::Build(&Root).expect("collect workspace topology");

	let Directories:BBTreeSet<&str> =
		Map.Crates.iter().map(|Each| Each.Directory.as_str()).collect();

	for Expected in [
		"Substrate/Hosted",
		"Substrate/Store",
		"Element/Common",
		"Element/Maintain",
		"Element/Maintain/CodegenContract",
		"Element/Maintain/CodegenDTO",
		"Element/Maintain/CodegenDTOModel",
		"Element/Maintain/CodegenEngine",
		"Element/Maintain/CodegenDiagnosticRegistry",
		"Element/Maintain/CodegenDirectoryFence",
		"Element/Maintain/CodegenEndpoint",
		"Element/Maintain/CodegenEnvironmentDescriptor",
		"Element/Maintain/CodegenEnvironmentRegistry",
		"Element/Maintain/CodegenIdentity",
		"Element/Maintain/CodegenLanguageFeatureSurface",
		"Element/Maintain/CodegenMainThreadProtocol",
		"Element/Maintain/CodegenObjectOwnership",
		"Element/Maintain/CodegenPathLayout",
		"Element/Maintain/CodegenProtocol",
		"Element/Maintain/CodegenReverse",
		"Element/Maintain/CodegenServices",
		"Element/Maintain/CodegenSkyBridgeAdapters",
		"Element/Maintain/CodegenTransport",
		"Element/Maintain/CodegenTerminalRegistry",
		"Element/Maintain/CodegenURISchemeRegistry",
		"Element/Maintain/CodegenValueConverters",
		"Element/Maintain/CodegenOutput",
		"Element/Maintain/CodegenProduct",
		"Element/Maintain/CodegenSync",
		"Element/Maintain/CodegenTier",
		"Element/Maintain/CodegenTransport",
		"Element/Maintain/DeriveChannel",
		"Element/Maintain/Derive",
		"Element/Maintain/DeriveHandler",
		"Element/Maintain/DeriveSkyChannel",
		"Element/Maintain/DeriveDTO",
		"Element/Maintain/DeriveDiscard",
		"Element/Maintain/DeriveEditor",
		"Element/Maintain/DeriveFactKeys",
		"Element/Maintain/DeriveImplementation",
		"Element/Maintain/DeriveReverse",
		"Element/Maintain/DeriveRun",
		"Element/Maintain/DeriveRuntime",
		"Element/Maintain/DeriveTrack",
		"Element/Maintain/DeriveTransport",
		"Element/Maintain/GeneratorRegistry",
		"Element/Maintain/ValidateModel",
		"Element/Maintain/Dependency",
		"Element/Maintain/ServiceGraph",
		"Element/Maintain/KnowledgeCore",
		"Element/Maintain/PerformanceDocumentation",
		"Element/Maintain/PerformanceCore",
		"Element/Maintain/TemplateCore",
		"Element/Maintain/ToolsCore",
		"Element/Maintain/ConfigurationCore",
		"Element/Maintain/Census",
		"Element/Maintain/CLIEliminate",
		"Element/Maintain/MaintainDeclaration",
		"Element/Maintain/DocumentationCore",
		"Element/Maintain/RunFallback",
		"Element/Maintain/RunVariable",
		"Element/Maintain/RunArgument",
		"Element/Maintain/RunSwitch",
		"Element/Maintain/RunError",
		"Element/Maintain/RunRender",
		"Element/Maintain/RunWorkbench",
		"Element/Maintain/RunMerge",
		"Element/Maintain/RunProfileModel",
		"Element/Maintain/RunConfig",
		"Element/Maintain/RunProfile",
		"Element/Maintain/LanguageAssociations",
		"Element/Maintain/AssetTables",
		"Element/Maintain/ContributionGraph",
		"Element/Maintain/VerificationMatrix",
		"Element/Maintain/FeatureMatrix",
		"Element/Maintain/WorkspaceTopology",
		"Element/Maintain/RunResolve",
		"Element/Maintain/RunLog",
		"Element/Maintain/RunWatcher",
		"Element/Maintain/BuildVariable",
		"Element/Maintain/BuildFallback",
		"Element/Maintain/BuildTarget",
		"Element/Maintain/BuildEnvironment",
		"Element/Maintain/BuildManifest",
		"Element/Maintain/BuildError",
		"Element/Maintain/BuildArgument",
		"Element/Maintain/Facts",
		"Element/Maintain/Manual",
		"Element/Mountain/Composition",
		"Element/Rest",
		"Element/Mountain",
	] {
		assert!(
			Directories.contains(Expected),
			"discovered crates lack `{Expected}`"
		);
	}

	let Dependencies:BBTreeMap<&str, &str> = Map
		.Workspace_Dependencies
		.iter()
		.map(|Each| (Each.Key.as_str(), Each.Path.as_str()))
		.collect();

	assert_eq!(Dependencies.get("Hosted"), Some(&"Substrate/Hosted"));

	// Maintain is the top-level maintenance consumer and is not shared
	// through [workspace.dependencies]; its leaf crates are.
	assert!(
		!Dependencies.contains_key("Maintain"),
		"Maintain must not be a [workspace.dependencies] entry: {Dependencies:?}"
	);

	assert_eq!(
		Dependencies.get("DeriveEditor"),
		Some(&"Element/Maintain/DeriveEditor")
	);

	assert_eq!(
		Dependencies.get("CodegenEngine"),
		Some(&"Element/Maintain/CodegenEngine")
	);

	let Declared = Hosted::Workspace::Read(&Root)
		.expect("root Cargo workspace")
		.Dependencies;

	for Row in &Map.Workspace_Dependencies {
		assert!(
			Declared.iter().any(|Key| Key == &Row.Key),
			"workspace dependency `{}` is not declared in root Cargo.toml",
			Row.Key
		);
	}

	assert!(
		Map.Crate_Edges.iter().any(|Each| {
			Each.From_Crate == "Maintain" && Each.To_Crate == "Hosted"
		}),
		"Maintain -> Hosted edge is missing"
	);

	assert!(
		Map.Crate_Edges.iter().any(|Each| {
			Each.From_Crate == "Maintain" && Each.To_Crate == "Rest"
		}),
		"Maintain -> Rest edge is missing"
	);
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
