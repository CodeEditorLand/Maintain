//! # WorkspaceTopology::Tests: pure splice/render tests and the checked-in drift proof
//!
//! ## Contract
//!
//! - Pure tests construct values directly and never write `Target` or any
//!   repository file.
//! - `Projections_Match_Checked_In_Manifests_And_Aliases` is the drift proof:
//!   it collects the topology of the checked-in repository, requires zero
//!   findings, requires every owned manifest/alias section and both typed
//!   projections to match their checked-in bytes, and requires crate discovery
//!   to see the known workspace members and internal edges.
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
		.expect("Maintain lives two directories below the Land root")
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
fn Splice_Replaces_Nested_Json_Member_And_Keeps_External_Entries() {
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
	let Package_Keys:BTreeSet<&str> =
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

	let Mut_Export_Keys:BTreeSet<(&str, &str)> = super::Owner::Exports
		.iter()
		.map(|Each| (Each.Package, Each.Subpath))
		.collect();

	assert_eq!(Mut_Export_Keys.len(), super::Owner::Exports.len());

	for Input in super::Owner::Ownership_Inputs {
		assert!(!Input.Path.is_empty());

		assert!(!Input.Owner.is_empty());

		assert!(!Input.Consumers.is_empty());
	}
}

#[test]
fn Render_Projects_Every_Declared_row_Deterministically() {
	let Root = Repository_Root();

	let Map = super::Collect::Build(&Root).expect("collect workspace topology");

	let Rust = super::Render::Rust(&Map).expect("render rust projection");

	let TypeScript =
		super::Render::TypeScript(&Map).expect("render typescript projection");

	assert_eq!(Rust, super::Render::Rust(&Map).expect("render rust twice"));

	assert_eq!(
		TypeScript,
		super::Render::TypeScript(&Map).expect("render typescript twice")
	);

	assert!(
		Rust.contains("pub static Packages:&[Package]"),
		"rust package rows"
	);

	assert!(
		Rust.contains("pub static CrateEdges:&[CrateEdge]"),
		"rust crate edges"
	);

	assert!(
		TypeScript.contains("export const TopologyPackages"),
		"ts package rows"
	);

	assert!(
		TypeScript.contains("export const SourceAliasBlocks"),
		"ts alias blocks"
	);

	assert!(Rust.contains(super::Contract::Schema), "rust schema tag");

	assert!(TypeScript.contains(super::Contract::Schema), "ts schema tag");

	for Package in &Map.Packages {
		assert!(
			Root.join(&Package.Manifest).is_file(),
			"package manifest {} is missing",
			Package.Manifest
		);
	}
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

	let Rust = super::Render::Rust(&Map).expect("render rust projection");

	let TypeScript =
		super::Render::TypeScript(&Map).expect("render typescript projection");

	let Checked_Rust = std::fs::read_to_string(
		Root.join(super::Contract::Rust_Projection_Relative),
	)
	.expect("checked-in rust projection readable");

	let Checked_TypeScript = std::fs::read_to_string(
		Root.join(super::Contract::TypeScript_Projection_Relative),
	)
	.expect("checked-in typescript projection readable");

	assert_eq!(
		Checked_Rust, Rust,
		"checked-in rust workspace topology projection differs from Render::Rust"
	);

	assert_eq!(
		Checked_TypeScript, TypeScript,
		"checked-in typescript workspace topology projection differs from Render::TypeScript"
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

	let Directories:BTreeSet<&str> =
		Map.Crates.iter().map(|Each| Each.Directory.as_str()).collect();

	for Expected in [
		"Substrate/Hosted",
		"Substrate/Store",
		"Element/Common",
		"Element/Maintain",
		"Element/Rest",
		"Element/Mountain",
	] {
		assert!(
			Directories.contains(Expected),
			"discovered crates lack `{Expected}`"
		);
	}

	let Dependencies:BTreeMap<&str, &str> = Map
		.Workspace_Dependencies
		.iter()
		.map(|Each| (Each.Key.as_str(), Each.Path.as_str()))
		.collect();

	assert_eq!(Dependencies.get("Hosted"), Some(&"Substrate/Hosted"));

	assert_eq!(Dependencies.get("Maintain"), Some(&"Element/Maintain"));

	for Standalone in super::Owner::Standalone_Crates {
		assert!(
			!Dependencies.contains_key(Standalone),
			"standalone crate `{Standalone}` must not be a workspace dependency"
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

#[test]
fn Member_Excludes_Matches_Workspace_Path_Boundaries() {
	let Excluded = vec![
		String::from("Element/Water"),
		String::from("Dependency/Development/Dependency/node"),
	];

	assert!(super::Member::Excludes(&Excluded, "Element/Water"));

	assert!(super::Member::Excludes(&Excluded, "Element/Water/Core"));

	assert!(super::Member::Excludes(
		&Excluded,
		"Element\\Water\\Core"
	));

	assert!(!super::Member::Excludes(&Excluded, "Element/Waterfall"));

	assert!(!super::Member::Excludes(&Excluded, "Element/Air"));
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
