//! # Build::Package::Tests: unit fixtures for the package source, copy, stage and emitter

use std::{
	path::{Path, PathBuf},
	time::{SystemTime, UNIX_EPOCH},
};

use bbtree::unsync::BBTreeMap;
use serde_json::json;

use super::{
	Cache,
	Checksum,
	Emit,
	Ledger,
	Schema::{
		Counts,
		Executable_Facts,
		Node_Facts,
		Package_Manifest,
		Package_Source,
		Schema_ID,
	},
	Source,
	Stage,
	Verify,
};

struct Temp {
	Path: PathBuf,
}

impl Temp {
	fn New(Name: &str) -> Self {
		let Unique = SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.map(|Each| Each.as_nanos())
			.unwrap_or(0);

		let Path = std::env::temp_dir().join(format!(
			"land-package-{Name}-{}-{Unique}",
			std::process::id()
		));

		std::fs::create_dir_all(&Path).expect("create temp root");

		Self { Path }
	}

	fn Write(&self, Relative: &str, Bytes: &[u8]) {
		Write_File(&self.Path, Relative, Bytes);
	}
}

impl Drop for Temp {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Path); }
}

fn Write_File(Base: &Path, Relative: &str, Bytes: &[u8]) {
	let Full = Base.join(Relative);

	if let Some(Parent) = Full.parent() {
		std::fs::create_dir_all(Parent).expect("create fixture parent");
	}

	std::fs::write(&Full, Bytes).expect("write fixture");
}

fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

fn Empty_Configuration() -> crate::Configuration::MaintainConfigurationRow {
	crate::Configuration::MaintainConfigurationRow {
		Binary: None,

		BuildCommands: None,

		CLI: None,

		EnvironmentPrefixes: None,

		EnvironmentVariables: None,

		Features: None,

		Profiles: BBTreeMap::new(),

		Templates: None,

		Version: String::from("1"),

		Workbench: None,
	}
}

fn Tauri_Node_Facts() -> Node_Facts {
	Node_Facts {
		Name: String::from("node.exe"),

		Source: String::from(
			"Element/SideCar/x86_64-pc-windows-msvc/NODE/24/node.exe",
		),

		Source_Version_Directory: String::from(
			"Element/SideCar/x86_64-pc-windows-msvc/NODE/24",
		),

		Version: String::from("v24.24.0"),
	}
}

fn Facts(Temp: &Temp) -> Package_Source {
	Package_Source {
		Land_Root: Temp.Path.display().to_string(),

		Build_Kind: String::from("product"),

		Source: String::from("Tauri"),

		Variant: String::from("Bundled"),

		Flavor: String::from("Bundled"),

		Profile: String::from("debug-bundled"),

		Target: String::from("debug"),

		Commit: String::from("0123456789abcdef0123456789abcdef01234567"),

		Command: String::from(
			"Maintain Build --Profile debug-bundled -- --no-bundle",
		),

		Host: String::from("win-x64"),

		Package_Root: Temp.Path.display().to_string(),

		App_Root: Temp.Path.join("app").display().to_string(),

		Target_Dir: String::from("Target/debug"),

		Map_Kind: String::from("tauriResources"),

		Map: json!({
			"../Cocoon/Target/Bootstrap/Implementation/Cocoon":"Cocoon/Target/Bootstrap/Implementation/Cocoon"
		}),

		Destinations: vec![String::from(
			"Cocoon/Target/Bootstrap/Implementation/Cocoon",
		)],

		Executable: Some(Executable_Facts {
			Name: String::from("Mountain.exe"),

			Override: false,

			Source: None,
		}),

		Executable_Path: None,

		Node: Tauri_Node_Facts(),

		HTTP_Entrypoint: None,

		HTTP_Entrypoint_Present: false,

		Test: None,

		Notes: vec![String::from("fixture")],
	}
}

fn Fixture(Name: &str) -> (Temp, Package_Source, Package_Manifest) {
	let Temp = Temp::New(Name);

	Temp.Write("app/Mountain.exe", b"mountain-executable-fixture");

	Temp.Write("app/node.exe", b"node-executable-fixture");

	Temp.Write(
		"app/out/vs/workbench/workbench.js",
		b"console.log('workbench');\n",
	);

	Temp.Write("app/node_modules/native/index.js", b"module.exports = 1;\n");

	Temp.Write(
		"app/out/vs/workbench/fixtures/üm laut汉语/汉语.txt",
		"汉语\n".as_bytes(),
	);

	let Input_Facts = Facts(&Temp);

	let Plan =
		crate::Build::Resolution::Plan::Fn(&Root(), "debug-bundled", &[])
			.expect("debug-bundled plan");

	let Manifest =
		Emit::Build_Manifest(&Input_Facts, &Plan, "2026-12-28T18:00:00+02:00")
			.expect("build manifest");

	(Temp, Input_Facts, Manifest)
}

/// A minimal Tauri package source rooted at `<Temp>/land` with one executable,
/// one node binary and two resource sources.
fn Tauri_Stage_Source(
	Temp: &Temp,

	Name: &str,
) -> (Package_Source, crate::Build::Resolution::Plan::ResolutionPlanRow) {
	let Land = Temp.Path.join("land");

	let Binary = format!("Mountain{}", std::env::consts::EXE_SUFFIX);

	Write_File(
		&Land,
		&format!("Target/debug/{Binary}"),
		b"mountain-executable-fixture",
	);

	let Triple = ::BuildTarget::Detect::Fn().expect("target triple");

	let Node = ::BuildTarget::Node::Executable::Fn(&Land, &Triple, "24");

	Write_File(
		&Land,
		&Node
			.strip_prefix(&Land)
			.expect("node under land")
			.display()
			.to_string(),
		b"node-executable-fixture",
	);

	Write_File(
		&Land,
		"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/index.js",
		b"module.exports = 'cocoon';\n",
	);

	Write_File(&Land, "Element/Sky/Target/Favicon/favicon.ico", b"icon");

	let Node_Name = Node
		.file_name()
		.expect("node file name")
		.to_string_lossy()
		.into_owned();

	let Package_Root = Temp
		.Path
		.join("built")
		.join(::Runtime::Host::Label::Fn())
		.join("Bundled")
		.join("Bundled")
		.join("debug-bundled");

	let Plan =
		crate::Build::Resolution::Plan::Fn(&Root(), "debug-bundled", &[])
			.expect("debug-bundled plan");

	(
		Package_Source {
			Land_Root: Land.display().to_string(),

			Build_Kind: String::from("product"),

			Source: String::from("Tauri"),

			Variant: String::from("Bundled"),

			Flavor: String::from("Bundled"),

			Profile: String::from("debug-bundled"),

			Target: String::from("debug"),

			Commit: String::from("0123456789abcdef0123456789abcdef01234567"),

			Command: String::from(
				"Maintain Build --Profile debug-bundled -- --no-bundle",
			),

			Host: ::Runtime::Host::Label::Fn(),

			Package_Root: Package_Root.display().to_string(),

			App_Root: Package_Root.join("app").display().to_string(),

			Target_Dir: Land.join("Target/debug").display().to_string(),

			Map_Kind: String::from("tauriResources"),

			Map: json!({
				"../Cocoon/Target/Bootstrap/Implementation/Cocoon":"Cocoon/Target/Bootstrap/Implementation/Cocoon",
				"../Sky/Target/Favicon":"Favicon"
			}),

			Destinations: vec![
				String::from("Cocoon/Target/Bootstrap/Implementation/Cocoon"),
				String::from("Favicon"),
			],

			Executable: Some(Executable_Facts {
				Name: Binary.clone(),

				Override: false,

				Source: None,
			}),

			Executable_Path: Some(
				Land.join("Target/debug").join(&Binary).display().to_string(),
			),

			Node: Node_Facts {
				Name: Node_Name,

				Source: Node.display().to_string(),

				Source_Version_Directory: Node
					.parent()
					.map(|Each| Each.display().to_string())
					.unwrap_or_default(),

				Version: String::from("v24.24.0"),
			},

			HTTP_Entrypoint: None,

			HTTP_Entrypoint_Present: false,

			Test: None,

			Notes: vec![String::from(Name)],
		},
		Plan,
	)
}

/// A minimal Rest package source rooted at `<Temp>/land` with the Rest tree and
/// one node binary.
fn Rest_Stage_Source(
	Temp: &Temp,

	Name: &str,
) -> (Package_Source, crate::Build::Resolution::Plan::ResolutionPlanRow) {
	let Land = Temp.Path.join("land");

	let Tree = Land.join("Element/Rest/Target/Microsoft/VSCode");

	Write_File(&Tree, "serve.js", b"serve();\n");

	Write_File(&Tree, "out/main.js", b"main();\n");

	Write_File(&Tree, "extensions/git/package.json", b"{\"name\":\"git\"}\n");

	Write_File(&Tree, "product.json", b"{\"nameShort\":\"Land\"}\n");

	let Triple = ::BuildTarget::Detect::Fn().expect("target triple");

	let Node = ::BuildTarget::Node::Executable::Fn(&Land, &Triple, "24");

	Write_File(
		&Land,
		&Node
			.strip_prefix(&Land)
			.expect("node under land")
			.display()
			.to_string(),
		b"node-executable-fixture",
	);

	let Node_Name = Node
		.file_name()
		.expect("node file name")
		.to_string_lossy()
		.into_owned();

	let Plan =
		crate::Build::Resolution::Plan::Fn(&Root(), "debug-server-node", &[])
			.expect("debug-server-node plan");

	let Segments: Vec<&str> = Plan.Staging.split('/').collect();

	let Package_Root = Temp
		.Path
		.join("built")
		.join(::Runtime::Host::Label::Fn())
		.join(&Plan.Staging);

	let Source = Package_Source {
		Land_Root: Land.display().to_string(),

		Build_Kind: String::from("product"),

		Source: String::from("Rest"),

		Variant: Segments[0].to_string(),

		Flavor: Segments[1].to_string(),

		Profile: Plan.Profile.clone(),

		Target: match Plan.Cargo_Profile.as_str() {
			"dev" => String::from("debug"),

			_ => String::from("release"),
		},

		Commit: String::from("0123456789abcdef0123456789abcdef01234567"),

		Command: Plan.Commands.first().cloned().unwrap_or_default(),

		Host: ::Runtime::Host::Label::Fn(),

		Package_Root: Package_Root.display().to_string(),

		App_Root: Package_Root.join("app").display().to_string(),

		Target_Dir: Tree.display().to_string(),

		Map_Kind: String::from("restTree"),

		Map: json!({}),

		Destinations: Vec::new(),

		Executable: None,

		Executable_Path: None,

		Node: Node_Facts {
			Name: Node_Name,

			Source: Node.display().to_string(),

			Source_Version_Directory: Node
				.parent()
				.map(|Each| Each.display().to_string())
				.unwrap_or_default(),

			Version: String::from("v24.24.0"),
		},

		HTTP_Entrypoint: Some(String::from("serve.js")),

		HTTP_Entrypoint_Present: false,

		Test: None,

		Notes: vec![String::from(Name)],
	};

	(Source, Plan)
}

#[test]
fn Emits_Canonical_Manifest_And_Verifies() {
	let (Temp, _Facts, Manifest) = Fixture("emit");

	let Outcome = Emit::Write_Manifest(&Manifest).expect("write manifest");

	assert_eq!(Outcome.Manifest.Schema, Schema_ID);

	assert_eq!(
		Outcome.Manifest.Counts,
		Counts {
			Files: 5,

			Directories: 7,

			Bytes: (b"mountain-executable-fixture".len()
				+ b"node-executable-fixture".len()
				+ b"console.log('workbench');\n".len()
				+ b"module.exports = 1;\n".len()
				+ "汉语\n".len()) as u64,
		}
	);

	let Manifest_Bytes =
		std::fs::read(Temp.Path.join("BUILD.json")).expect("read BUILD.json");

	assert_ne!(&Manifest_Bytes[..3], &[0xEFu8, 0xBB, 0xBF]);

	let Parsed: Package_Manifest =
		serde_json::from_slice(&Manifest_Bytes).expect("parse BUILD.json");

	assert_eq!(Parsed, Outcome.Manifest);

	let Plan = Parsed.Plan.as_ref().expect("plan projection");

	assert_eq!(Plan.Profile, "debug-bundled");

	assert_eq!(
		Plan.Features,
		vec![
			String::from("FeatureCore"),
			String::from("DebugREPL"),
			String::from("DevLog")
		]
	);

	assert_eq!(Parsed.Features, Plan.Features);

	let Executable_Hash = Parsed.Executable_SHA256.as_ref().expect("exe hash");

	assert_eq!(Executable_Hash.len(), 64);

	assert!(Executable_Hash.bytes().all(|Each| Each.is_ascii_hexdigit()));

	assert_eq!(Executable_Hash, &Executable_Hash.to_ascii_uppercase());

	assert_eq!(Parsed.Node.SHA256.len(), 64);

	let Sums_Bytes = std::fs::read(Temp.Path.join("SHA256SUMS.txt"))
		.expect("read SHA256SUMS.txt");

	assert_ne!(&Sums_Bytes[..3], &[0xEFu8, 0xBB, 0xBF]);

	let Text = String::from_utf8(Sums_Bytes).expect("checksum UTF-8");

	let Lines: Vec<&str> = Text.lines().collect();

	assert_eq!(Lines.len(), 6);

	assert!(
		Lines[0]
			.starts_with(&format!("{}  BUILD.json", Outcome.Manifest_SHA256))
	);

	assert!(Text.contains("app/out/vs/workbench/workbench.js"));

	assert!(Text.contains("app/node_modules/native/index.js"));

	assert!(
		Text.contains("app/out/vs/workbench/fixtures/üm laut汉语/汉语.txt")
	);

	let Parsed_Sums = Checksum::Parse(&Text);

	assert_eq!(Parsed_Sums.Malformed_Count, 0);

	assert_eq!(Parsed_Sums.Duplicate_Count, 0);

	assert!(Parsed_Sums.Sorted);

	let mut Sorted: Vec<String> =
		Parsed_Sums.Rows.iter().map(|Each| Each.Path.clone()).collect();

	let Original = Sorted.clone();

	Sorted.sort();

	assert_eq!(Original, Sorted);

	let Report = Verify::Verify_Package(&Temp.Path);

	assert!(Report.Verified, "errors: {:?}", Report.Errors);

	assert!(Report.Errors.is_empty());

	assert!(Report.Warnings.is_empty());

	assert!(Report.Counts.as_ref().expect("counts").Matched);

	assert!(Report.Executable.Matched);

	assert!(Report.Node.Matched);

	assert_eq!(Report.Sums.Entries, 6);

	assert_eq!(Report.Sums.Checked, 6);

	assert_eq!(Report.Sums.Bad, 0);

	assert_eq!(Report.Sums.Missing, 0);

	assert_eq!(Report.Sums.Unlisted, 0);

	assert_eq!(Report.Sums.Extra, 0);

	assert!(Report.Sums.UTF_No_BOM);

	assert!(Report.Sums.Sorted);

	let Projection =
		Ledger::Project_Ledger(&Temp.Path, false).expect("ledger projection");

	assert_eq!(Projection.Artifacts.len(), 1);

	assert_eq!(
		Projection.Artifacts[0]
			.Identity
			.as_ref()
			.expect("ledger identity")
			.Profile,
		"debug-bundled"
	);

	assert_eq!(Projection.Artifacts[0].Verified, None);

	let Verified_Projection = Ledger::Project_Ledger(&Temp.Path, true)
		.expect("verified ledger projection");

	assert_eq!(Verified_Projection.Artifacts[0].Verified, Some(true));

	assert!(Verified_Projection.Artifacts[0].Errors.is_empty());
}

#[test]
fn Verify_Refuses_Tampered_Unlisted_And_Bom() {
	let (Temp, _Facts, Manifest) = Fixture("tamper");

	Emit::Write_Manifest(&Manifest).expect("write manifest");

	Temp.Write("app/out/vs/workbench/workbench.js", b"tampered workbench\n");

	let Report = Verify::Verify_Package(&Temp.Path);

	assert!(!Report.Verified);

	assert_eq!(Report.Sums.Bad, 1);

	assert!(Report.Errors.iter().any(|Each| Each.contains("hash mismatch")));

	Temp.Write("app/unlisted.txt", b"extra");

	let Report = Verify::Verify_Package(&Temp.Path);

	assert!(!Report.Verified);

	assert_eq!(Report.Sums.Unlisted, 1);

	assert!(Report.Errors.iter().any(|Each| Each.contains("not listed")));

	let Sums_Path = Temp.Path.join("SHA256SUMS.txt");

	let Text = std::fs::read_to_string(&Sums_Path).expect("read checksum text");

	let mut Bytes = vec![0xEFu8, 0xBB, 0xBF];

	Bytes.extend_from_slice(Text.as_bytes());

	std::fs::write(&Sums_Path, Bytes).expect("write BOM checksum");

	let Report = Verify::Verify_Package(&Temp.Path);

	assert!(!Report.Verified);

	assert!(!Report.Sums.UTF_No_BOM);

	assert!(Report.Errors.iter().any(|Each| Each.contains("BOM")));
}

#[test]
fn Refuses_Labels_That_Disagree_With_Plan() {
	let (Temp, Input_Facts, _Manifest) = Fixture("refuse");

	let Plan =
		crate::Build::Resolution::Plan::Fn(&Root(), "debug-bundled", &[])
			.expect("debug-bundled plan");

	let mut Wrong_Variant = Input_Facts.clone();

	Wrong_Variant.Variant = String::from("Wrong");

	assert!(
		Emit::Build_Manifest(
			&Wrong_Variant,
			&Plan,
			"2026-12-28T18:00:00+02:00"
		)
		.is_err()
	);

	let mut Wrong_Source = Input_Facts.clone();

	Wrong_Source.Source = String::from("Rest");

	assert!(
		Emit::Build_Manifest(&Wrong_Source, &Plan, "2026-12-28T18:00:00+02:00")
			.is_err()
	);

	let mut Wrong_Target = Input_Facts.clone();

	Wrong_Target.Target = String::from("release");

	assert!(
		Emit::Build_Manifest(&Wrong_Target, &Plan, "2026-12-28T18:00:00+02:00")
			.is_err()
	);

	let mut Wrong_Flavor = Input_Facts;

	Wrong_Flavor.Flavor = String::from("Reactor");

	assert!(
		Emit::Build_Manifest(&Wrong_Flavor, &Plan, "2026-12-28T18:00:00+02:00")
			.is_err()
	);

	let _ = Temp;
}

#[test]
fn Parses_Legacy_Manifest_Without_Plan() {
	let Parsed: Package_Manifest = serde_json::from_str(
		r#"{
		"schema": "land.portable-package/v1",
		"createdAt": "2026-12-28T14:45:18.9434755+02:00",
		"buildKind": "product",
		"source": "Tauri",
		"variant": "Bundled",
		"flavor": "Bundled",
		"profile": "debug-bundled",
		"target": "debug",
		"commit": "0123456789abcdef0123456789abcdef01234567",
		"command": "Executing: Legacy -- pnpm tauri build --no-bundle",
		"host": "win-x64",
		"packageRoot": "C:/package",
		"appRoot": "C:/package/app",
		"targetDir": "C:/target",
		"mapKind": "tauriResources",
		"map": {},
		"destinations": [],
		"counts": { "files": 0, "directories": 0, "bytes": 0 },
		"exe": null,
		"exeSha256": null,
		"node": {
			"name": "node.exe",
			"source": "C:/node/node.exe",
			"sourceVersionDirectory": "C:/node",
			"version": "v24.24.0",
			"sha256": "48D1892809AC34D21AED7B21B3FBF6D6A4273B34A6637215E02F2D8FCEFCB38E"
		},
		"httpEntrypoint": null,
		"httpEntrypointPresent": false,
		"test": null,
		"testBuild": null,
		"notes": []
	}"#,
	)
	.expect("parse legacy manifest");

	assert!(Parsed.Plan.is_none());

	assert!(Parsed.Features.is_empty());

	assert_eq!(Parsed.Profile, "debug-bundled");

	assert_eq!(Parsed.Executable, None);
}

#[test]
fn Parses_Checksum_Lines_And_Rejects_Traversal() {
	let Hash = "A".repeat(64);

	let Text = format!("{Hash}  BUILD.json\n{Hash}  app/a.txt\n");

	let Parsed = Checksum::Parse(&Text);

	assert!(Parsed.Sorted);

	assert_eq!(Parsed.Rows.len(), 2);

	assert_eq!(Parsed.Malformed_Count, 0);

	assert_eq!(Parsed.Duplicate_Count, 0);

	let Bad =
		format!("{Hash}  ../escape.txt\n{Hash} app/one-space.txt\nshort\n");

	let Parsed = Checksum::Parse(&Bad);

	assert_eq!(Parsed.Rows.len(), 0);

	assert_eq!(Parsed.Malformed_Count, 3);

	let Duplicate = format!("{Hash}  BUILD.json\n{Hash}  BUILD.json\n");

	let Parsed = Checksum::Parse(&Duplicate);

	assert_eq!(Parsed.Rows.len(), 1);

	assert_eq!(Parsed.Duplicate_Count, 1);

	let Unsorted = format!("{Hash}  app/b.txt\n{Hash}  app/a.txt\n");

	let Parsed = Checksum::Parse(&Unsorted);

	assert_eq!(Parsed.Rows.len(), 2);

	assert!(!Parsed.Sorted);
}

#[test]
fn Source_Derives_Plan_Labels_And_Node_Facts() {
	let Temp = Temp::New("source");

	let Land = Temp.Path.join("land");

	std::fs::create_dir_all(&Land).expect("land root");

	let Real_Root = Root();

	let Context = crate::Build::Resolution::Plan::Resolve(
		&Real_Root,
		"debug-bundled",
		&[],
		&[],
		&Empty_Configuration(),
	)
	.expect("resolve debug-bundled");

	let Triple = ::BuildTarget::Detect::Fn().expect("target triple");

	let Node = ::BuildTarget::Node::Executable::Fn(&Land, &Triple, "24");

	if let Some(Parent) = Node.parent() {
		std::fs::create_dir_all(Parent).expect("node directory");
	}

	std::fs::write(&Node, b"node-fixture").expect("node executable");

	Write_File(
		&Land,
		"Element/SideCar/Cache.json",
		format!("{{\"Entries\":{{\"{Triple}/NODE/24\":\"v24.24.0\"}}}}")
			.as_bytes(),
	);

	let Request = Stage::Request {
		Requested: true,

		Package_Root: None,

		Built_Root: None,

		Exe_Path: None,
	};

	let Derived =
		Source::Derive(&Land, &Context.Plan, &Context.Environment, &Request)
			.expect("derive package source");

	let Segments: Vec<&str> = Context.Plan.Staging.split('/').collect();

	let Host = ::Runtime::Host::Label::Fn();

	let Package_Root =
		Land.join("built").join(&Host).join(&Context.Plan.Staging);

	assert_eq!(Derived.Variant, Segments[0]);

	assert_eq!(Derived.Flavor, Segments[1]);

	assert_eq!(Derived.Profile, "debug-bundled");

	assert_eq!(Derived.Source, "Tauri");

	assert_eq!(Derived.Target, "debug");

	assert_eq!(Derived.Host, Host);

	assert_eq!(Derived.Package_Root, Package_Root.display().to_string());

	assert_eq!(
		Derived.App_Root,
		Package_Root.join("app").display().to_string()
	);

	assert_eq!(
		Derived.Node.Name,
		Node.file_name().expect("node name").to_string_lossy().to_string()
	);

	assert_eq!(Derived.Node.Version, "v24.24.0");

	assert_eq!(Derived.Node.Source, Node.display().to_string());

	assert_eq!(Derived.Map_Kind, "tauriResources");

	assert!(Derived.Map.is_object());

	assert!(!Derived.Destinations.is_empty());

	let mut Sorted = Derived.Destinations.clone();

	Sorted.sort();

	Sorted.dedup();

	assert_eq!(Derived.Destinations, Sorted);

	assert_eq!(
		Derived.Executable.as_ref().expect("executable record").Name,
		format!("Mountain{}", std::env::consts::EXE_SUFFIX)
	);

	assert!(Derived.Executable_Path.is_some());
}

#[test]
fn Stages_Tauri_Fixture_And_Cleans_Stale_App() {
	let Temp = Temp::New("stage-tauri");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "tauri");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let Staged = Stage::Stage_Source(&Source, &Plan).expect("stage Tauri");

	assert!(Staged.Verification.Verified, "{:?}", Staged.Verification.Errors);

	assert_eq!(Staged.Manifest.Source, "Tauri");

	assert_eq!(Staged.Manifest.Variant, "Bundled");

	assert_eq!(Staged.Manifest.Flavor, "Bundled");

	assert_eq!(Staged.Manifest.Map_Kind, "tauriResources");

	assert!(Staged.Manifest.Executable.is_some());

	assert!(Staged.Manifest.Executable_SHA256.is_some());

	assert_eq!(Staged.Verification.Sums.Entries as usize, Staged.Sums_Entries);

	assert!(Package_Root.join("BUILD.json").is_file());

	assert!(Package_Root.join("SHA256SUMS.txt").is_file());

	let Binary = format!("Mountain{}", std::env::consts::EXE_SUFFIX);

	assert!(Package_Root.join("app").join(&Binary).is_file());

	assert!(Package_Root.join("app").join(&Source.Node.Name).is_file());

	assert!(
		Package_Root
			.join("app/Cocoon/Target/Bootstrap/Implementation/Cocoon/index.js")
			.is_file()
	);

	assert!(Package_Root.join("app/Favicon/favicon.ico").is_file());

	// A stale app file and a file outside app/ survive the first stage.
	Write_File(&Package_Root, "app/stale.txt", b"stale");

	Write_File(&Package_Root, "keep.txt", b"keep");

	let Again = Stage::Stage_Source(&Source, &Plan).expect("restage Tauri");

	assert!(Again.Verification.Verified, "{:?}", Again.Verification.Errors);

	assert!(!Package_Root.join("app/stale.txt").exists());

	assert!(Package_Root.join("keep.txt").is_file());
}

#[test]
fn Stages_Rest_Fixture_With_Serve_Entrypoint() {
	let Temp = Temp::New("stage-rest");

	let (Source, Plan) = Rest_Stage_Source(&Temp, "rest");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let Staged = Stage::Stage_Source(&Source, &Plan).expect("stage Rest");

	assert!(Staged.Verification.Verified, "{:?}", Staged.Verification.Errors);

	assert_eq!(Staged.Manifest.Source, "Rest");

	assert_eq!(Staged.Manifest.Map_Kind, "restTree");

	assert_eq!(Staged.Manifest.Executable, None);

	assert_eq!(Staged.Manifest.HTTP_Entrypoint.as_deref(), Some("serve.js"));

	assert!(Staged.Manifest.HTTP_Entrypoint_Present);

	assert!(Package_Root.join("app/serve.js").is_file());

	assert!(Package_Root.join("app/out/main.js").is_file());

	assert!(Package_Root.join("app/extensions/git/package.json").is_file());

	assert!(Package_Root.join("app/product.json").is_file());

	assert!(Package_Root.join("app").join(&Source.Node.Name).is_file());
}

#[test]
fn Refuses_Missing_Executable_Node_Resource_And_Unsafe_Destination() {
	let Temp = Temp::New("stage-refuse");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "refuse");

	let mut Missing_Exe = Source.clone();

	Missing_Exe.Executable_Path = Some(
		Temp.Path.join("land/Target/debug/absent.exe").display().to_string(),
	);

	let Cause = Stage::Stage_Source(&Missing_Exe, &Plan).unwrap_err();

	assert!(Cause.contains("executable is missing"), "{Cause}");

	let mut Missing_Node = Source.clone();

	Missing_Node.Node.Source = Temp
		.Path
		.join("land/Element/SideCar/absent/node.exe")
		.display()
		.to_string();

	let Cause = Stage::Stage_Source(&Missing_Node, &Plan).unwrap_err();

	assert!(Cause.contains("node executable is missing"), "{Cause}");

	let mut Missing_Resource = Source.clone();

	Missing_Resource.Map = json!({
		"../Cocoon/Target/Bootstrap/Implementation/Cocoon":"Cocoon/Target/Bootstrap/Implementation/Cocoon",
		"../Missing/Resource":"Missing"
	});

	let Cause = Stage::Stage_Source(&Missing_Resource, &Plan).unwrap_err();

	assert!(Cause.contains("package resource source"), "{Cause}");

	let mut Escaping_Destination = Source.clone();

	Escaping_Destination.Map = json!({
		"../Cocoon/Target/Bootstrap/Implementation/Cocoon":"../escape.txt"
	});

	let Cause = Stage::Stage_Source(&Escaping_Destination, &Plan).unwrap_err();

	assert!(Cause.contains("not a safe relative path"), "{Cause}");

	assert!(
		!PathBuf::from(&Source.Package_Root)
			.parent()
			.expect("package parent")
			.join("escape.txt")
			.exists()
	);

	let mut Absolute_Destination = Source.clone();

	Absolute_Destination.Map = json!({
		"../Cocoon/Target/Bootstrap/Implementation/Cocoon":"C:/escape.txt"
	});

	let Cause = Stage::Stage_Source(&Absolute_Destination, &Plan).unwrap_err();

	assert!(Cause.contains("not a safe relative path"), "{Cause}");

	let mut Wrong_App_Root = Source.clone();

	Wrong_App_Root.App_Root = Temp.Path.join("elsewhere").display().to_string();

	let Cause = Stage::Stage_Source(&Wrong_App_Root, &Plan).unwrap_err();

	assert!(Cause.contains("is not <packageRoot>/app"), "{Cause}");
}

#[test]
fn Dereferences_Symlinks_And_Refuses_Cycles() {
	let Temp = Temp::New("stage-symlink");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "symlink");

	let Land = Temp.Path.join("land");

	let Resource =
		Land.join("Element/Cocoon/Target/Bootstrap/Implementation/Cocoon");

	let Real = Resource.join("real.txt");

	std::fs::write(&Real, b"real-content").expect("real file");

	if !Create_Symlink_File(&Real, &Resource.join("link.txt")) {
		return;
	}

	let Staged = Stage::Stage_Source(&Source, &Plan).expect("stage symlink");

	assert!(Staged.Verification.Verified, "{:?}", Staged.Verification.Errors);

	let Copied = PathBuf::from(&Source.Package_Root)
		.join("app/Cocoon/Target/Bootstrap/Implementation/Cocoon/link.txt");

	assert_eq!(
		std::fs::read(&Copied).expect("copied symlink target"),
		b"real-content"
	);

	if !Create_Symlink_Dir(&Resource, &Resource.join("loop")) {
		return;
	}

	let Cause = Stage::Stage_Source(&Source, &Plan).unwrap_err();

	assert!(Cause.contains("cycle"), "{Cause}");
}

#[test]
fn Skips_Unchanged_Package_Copy_And_Still_Verifies() {
	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("cache-hit");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "cache-hit");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let (First, First_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let First = First.expect("first stage");

	assert!(First.Verification.Verified, "{:?}", First.Verification.Errors);

	assert_eq!(First_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(First_Decision.Why, Hosted::Stage::Why_Rebuilt::Cold);

	// A hit skips only the app copy: manifest emit, atomic write and package
	// verification must still recreate both package-root files and verify.
	std::fs::remove_file(Package_Root.join("BUILD.json"))
		.expect("remove BUILD.json");

	std::fs::remove_file(Package_Root.join("SHA256SUMS.txt"))
		.expect("remove SHA256SUMS.txt");

	let (Second, Second_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Second = Second.expect("second stage");

	assert_eq!(Second_Decision.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(Second_Decision.Why, Hosted::Stage::Why_Rebuilt::Current);

	assert!(Second.Verification.Verified, "{:?}", Second.Verification.Errors);

	assert_eq!(Second.Verification.Sums.Entries as usize, Second.Sums_Entries);

	assert!(Package_Root.join("BUILD.json").is_file());

	assert!(Package_Root.join("SHA256SUMS.txt").is_file());

	assert_eq!(First.Sums_Entries, Second.Sums_Entries);
}

#[test]
fn Copy_Cache_Invalidates_On_Changed_Binary_Resource_And_Rest_Tree() {
	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("cache-input");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "cache-input");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let Land = Temp.Path.join("land");

	let Binary = format!("Mountain{}", std::env::consts::EXE_SUFFIX);

	Stage::Stage_Source(&Source, &Plan).expect("first Tauri stage");

	Write_File(
		&Land,
		&format!("Target/debug/{Binary}"),
		b"mountain-executable-updated",
	);

	let (Changed_Binary, Changed_Binary_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Changed_Binary = Changed_Binary.expect("changed binary");

	assert!(
		Changed_Binary.Verification.Verified,
		"{:?}",
		Changed_Binary.Verification.Errors
	);

	assert_eq!(
		Changed_Binary_Decision.Cache,
		Hosted::Stage::Cache_Status::Miss
	);

	assert_eq!(
		Changed_Binary_Decision.Why,
		Hosted::Stage::Why_Rebuilt::Input_Changed
	);

	assert_eq!(
		std::fs::read(Package_Root.join("app").join(&Binary))
			.expect("updated binary"),
		b"mountain-executable-updated"
	);

	Write_File(
		&Land,
		"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/index.js",
		b"module.exports = 'cocoon-updated';\n",
	);

	let (Changed_Resource, Changed_Resource_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Changed_Resource = Changed_Resource.expect("changed resource");

	assert!(
		Changed_Resource.Verification.Verified,
		"{:?}",
		Changed_Resource.Verification.Errors
	);

	assert_eq!(
		Changed_Resource_Decision.Cache,
		Hosted::Stage::Cache_Status::Miss
	);

	assert_eq!(
		Changed_Resource_Decision.Why,
		Hosted::Stage::Why_Rebuilt::Input_Changed
	);

	assert_eq!(
		std::fs::read(Package_Root.join(
			"app/Cocoon/Target/Bootstrap/Implementation/Cocoon/index.js"
		))
		.expect("updated resource"),
		b"module.exports = 'cocoon-updated';\n"
	);

	let (Rest_Source, Rest_Plan) = Rest_Stage_Source(&Temp, "cache-rest");

	let Rest_Root = PathBuf::from(&Rest_Source.Package_Root);

	let First_Rest = Stage::Stage_Source(&Rest_Source, &Rest_Plan)
		.expect("first Rest stage");

	assert!(First_Rest.Verification.Verified);

	// A file under `out/` is part of the package even though generic tree
	// digests prune that directory name.
	Write_File(
		&Land,
		"Element/Rest/Target/Microsoft/VSCode/out/main.js",
		b"main('updated');\n",
	);

	let (Changed_Rest, Changed_Rest_Decision) =
		Stage::Stage_Source_With_Decision(&Rest_Source, &Rest_Plan);

	let Changed_Rest = Changed_Rest.expect("changed Rest tree");

	assert!(
		Changed_Rest.Verification.Verified,
		"{:?}",
		Changed_Rest.Verification.Errors
	);

	assert_eq!(Changed_Rest_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Changed_Rest_Decision.Why,
		Hosted::Stage::Why_Rebuilt::Input_Changed
	);

	assert_eq!(
		std::fs::read(Rest_Root.join("app/out/main.js")).expect("updated out"),
		b"main('updated');\n"
	);
}

#[test]
fn Copy_Cache_Rebuilds_On_Missing_Or_Changed_App_Output() {
	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("cache-output");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "cache-output");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let App_Root = Package_Root.join("app");

	Stage::Stage_Source(&Source, &Plan).expect("first stage");

	let Resource = App_Root.join("Favicon/favicon.ico");

	assert!(Resource.is_file());

	std::fs::remove_file(&Resource).expect("remove app resource");

	let (Restored, Restored_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Restored = Restored.expect("restore removed output");

	assert!(
		Restored.Verification.Verified,
		"{:?}",
		Restored.Verification.Errors
	);

	assert_eq!(Restored_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Restored_Decision.Why,
		Hosted::Stage::Why_Rebuilt::Output_Changed
	);

	assert_eq!(std::fs::read(&Resource).expect("restored resource"), b"icon");

	Write_File(&App_Root, "Favicon/favicon.ico", b"tampered");

	let (Repaired, Repaired_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Repaired = Repaired.expect("repair changed output");

	assert!(
		Repaired.Verification.Verified,
		"{:?}",
		Repaired.Verification.Errors
	);

	assert_eq!(Repaired_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Repaired_Decision.Why,
		Hosted::Stage::Why_Rebuilt::Output_Changed
	);

	assert_eq!(std::fs::read(&Resource).expect("repaired resource"), b"icon");

	Write_File(&App_Root, "out/extra.js", b"extra();\n");

	let (Cleaned, Cleaned_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Cleaned = Cleaned.expect("clean added output");

	assert!(Cleaned.Verification.Verified, "{:?}", Cleaned.Verification.Errors);

	assert_eq!(Cleaned_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Cleaned_Decision.Why,
		Hosted::Stage::Why_Rebuilt::Output_Changed
	);

	assert!(!App_Root.join("out/extra.js").exists());

	std::fs::remove_dir_all(&App_Root).expect("remove app root");

	let (Rebuilt, Rebuilt_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Rebuilt = Rebuilt.expect("rebuild missing app root");

	assert!(Rebuilt.Verification.Verified, "{:?}", Rebuilt.Verification.Errors);

	assert_eq!(Rebuilt_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Rebuilt_Decision.Why,
		Hosted::Stage::Why_Rebuilt::Output_Missing
	);

	assert!(App_Root.join("Favicon/favicon.ico").is_file());
}

#[test]
fn Incremental_Restage_Reuses_Unchanged_Copies_Changed_Adds_And_Removes_Deleted()
 {
	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("incremental");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "incremental");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let Land = Temp.Path.join("land");

	let Binary = format!("Mountain{}", std::env::consts::EXE_SUFFIX);

	let (First, First_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let First = First.expect("first stage");

	assert!(First.Verification.Verified, "{:?}", First.Verification.Errors);

	assert_eq!(First_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(First_Decision.Why, Hosted::Stage::Why_Rebuilt::Cold);

	assert_eq!(First_Decision.Copied, 4);

	assert_eq!(First_Decision.Reused, 0);

	assert_eq!(First_Decision.Removed, 0);

	// One changed resource: only that file is copied; the binary, node and
	// unchanged resource are reused from the previous app tree by digest.
	Write_File(
		&Land,
		"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/index.js",
		b"module.exports = 'cocoon-incremental';\n",
	);

	let (Changed, Changed_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Changed = Changed.expect("changed resource restage");

	assert!(Changed.Verification.Verified, "{:?}", Changed.Verification.Errors);

	assert_eq!(Changed_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Changed_Decision.Why, Hosted::Stage::Why_Rebuilt::Input_Changed);

	assert_eq!(Changed_Decision.Reused, 3);

	assert_eq!(Changed_Decision.Copied, 1);

	assert_eq!(Changed_Decision.Removed, 0);

	assert_eq!(
		std::fs::read(Package_Root.join(
			"app/Cocoon/Target/Bootstrap/Implementation/Cocoon/index.js"
		))
		.expect("updated resource"),
		b"module.exports = 'cocoon-incremental';\n"
	);

	// A new source file is copied while the existing four are reused.
	Write_File(
		&Land,
		"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/extra.js",
		b"extra();\n",
	);

	let (Added, Added_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Added = Added.expect("added resource restage");

	assert!(Added.Verification.Verified, "{:?}", Added.Verification.Errors);

	assert_eq!(Added_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Added_Decision.Why, Hosted::Stage::Why_Rebuilt::Input_Changed);

	assert_eq!(Added_Decision.Reused, 4);

	assert_eq!(Added_Decision.Copied, 1);

	assert_eq!(Added_Decision.Removed, 0);

	assert!(
		Package_Root
			.join("app/Cocoon/Target/Bootstrap/Implementation/Cocoon/extra.js")
			.is_file()
	);

	// Removing the source file drops it from app/ on the atomic swap.
	std::fs::remove_file(Land.join(
		"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/extra.js",
	))
	.expect("remove source extra");

	let (Deleted, Deleted_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Deleted = Deleted.expect("deleted resource restage");

	assert!(Deleted.Verification.Verified, "{:?}", Deleted.Verification.Errors);

	assert_eq!(Deleted_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Deleted_Decision.Why, Hosted::Stage::Why_Rebuilt::Input_Changed);

	assert_eq!(Deleted_Decision.Reused, 4);

	assert_eq!(Deleted_Decision.Copied, 0);

	assert_eq!(Deleted_Decision.Removed, 1);

	assert!(
		!Package_Root
			.join("app/Cocoon/Target/Bootstrap/Implementation/Cocoon/extra.js")
			.exists()
	);

	assert!(Package_Root.join("app").join(&Binary).is_file());

	assert!(Package_Root.join("app/Favicon/favicon.ico").is_file());
}

#[test]
fn Reuses_Unchanged_Manifest_Checksums_And_Verify_Report_Across_Stages() {
	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("reuse");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "reuse");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let (First, First_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let First = First.expect("first stage");

	assert!(First.Verification.Verified, "{:?}", First.Verification.Errors);

	assert_eq!(First_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	let Report = serde_json::to_string_pretty(&First.Verification)
		.expect("render verify report");

	let Probe =
		crate::Build::Package::Probe::Probe_Package(&Package_Root, &Report);

	assert!(Probe.Passed, "{:?}", Probe.Findings);

	let Manifest_Path = Package_Root.join("BUILD.json");

	let Sums_Path = Package_Root.join("SHA256SUMS.txt");

	let Manifest_Bytes =
		std::fs::read(&Manifest_Path).expect("read BUILD.json");

	let Sums_Bytes = std::fs::read(&Sums_Path).expect("read SHA256SUMS.txt");

	let Manifest_Modified = std::fs::metadata(&Manifest_Path)
		.expect("manifest metadata")
		.modified()
		.expect("manifest modified");

	let Sums_Modified = std::fs::metadata(&Sums_Path)
		.expect("sums metadata")
		.modified()
		.expect("sums modified");

	// The second stage is a cache hit and must reuse BUILD.json (including
	// Created_At), SHA256SUMS.txt and the verify report captured before it.
	let (Second, Second_Decision) =
		Stage::Stage_Source_With_Decision(&Source, &Plan);

	let Second = Second.expect("second stage");

	assert_eq!(Second_Decision.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(Second_Decision.Why, Hosted::Stage::Why_Rebuilt::Current);

	assert_eq!(Second_Decision.Reused, 4);

	assert_eq!(Second_Decision.Copied, 0);

	assert_eq!(Second_Decision.Removed, 0);

	assert!(Second.Verification.Verified, "{:?}", Second.Verification.Errors);

	assert_eq!(Second.Manifest.Created_At, First.Manifest.Created_At);

	assert_eq!(Second.Manifest_SHA256, First.Manifest_SHA256);

	assert_eq!(Second.Sums_SHA256, First.Sums_SHA256);

	assert_eq!(Second.Sums_Entries, First.Sums_Entries);

	assert_eq!(
		std::fs::read(&Manifest_Path).expect("read reused BUILD.json"),
		Manifest_Bytes
	);

	assert_eq!(
		std::fs::read(&Sums_Path).expect("read reused SHA256SUMS.txt"),
		Sums_Bytes
	);

	assert_eq!(
		std::fs::metadata(&Manifest_Path)
			.expect("reused manifest metadata")
			.modified()
			.expect("reused manifest modified"),
		Manifest_Modified
	);

	assert_eq!(
		std::fs::metadata(&Sums_Path)
			.expect("reused sums metadata")
			.modified()
			.expect("reused sums modified"),
		Sums_Modified
	);

	// Shared-package lane reuse: the conformance lane probes the package with
	// the verify report captured before the trace lane staged it again.
	let Reused_Probe =
		crate::Build::Package::Probe::Probe_Package(&Package_Root, &Report);

	assert!(Reused_Probe.Passed, "{:?}", Reused_Probe.Findings);

	assert!(Reused_Probe.Manifest_Digest_Matched);

	assert!(Reused_Probe.Fresh_Verified);
}

#[test]
fn Full_Package_Stage_Cache_Hits_And_Invalidates_On_Input_Change() {
	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("stage-cache");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "stage-cache");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let Land = Temp.Path.join("land");

	let (First, First_Copy, First_Stage) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	let First = First.expect("first stage");

	assert!(First.Verification.Verified, "{:?}", First.Verification.Errors);

	assert_eq!(First_Copy.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(First_Stage.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(First_Stage.Why, Hosted::Stage::Why_Rebuilt::Cold);

	assert!(First_Stage.Changed);

	assert!(First_Stage.Input_Digest.is_some());

	assert!(First_Stage.Output_Digest.is_some());

	let Manifest_Bytes =
		std::fs::read(Package_Root.join("BUILD.json")).expect("manifest bytes");

	let Sums_Bytes =
		std::fs::read(Package_Root.join("SHA256SUMS.txt")).expect("sums bytes");

	let (Second, Second_Copy, Second_Stage) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	let Second = Second.expect("second stage");

	assert_eq!(Second_Copy.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(Second_Stage.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(Second_Stage.Why, Hosted::Stage::Why_Rebuilt::Current);

	assert!(!Second_Stage.Changed);

	assert_eq!(Second_Stage.Input_Digest, First_Stage.Input_Digest);

	assert_eq!(Second_Stage.Output_Digest, First_Stage.Output_Digest);

	assert_eq!(Second.Manifest.Created_At, First.Manifest.Created_At);

	assert_eq!(Second.Manifest_SHA256, First.Manifest_SHA256);

	assert_eq!(Second.Sums_SHA256, First.Sums_SHA256);

	assert_eq!(Second.Verification, First.Verification);

	assert_eq!(
		std::fs::read(Package_Root.join("BUILD.json")).expect("manifest bytes"),
		Manifest_Bytes
	);

	assert_eq!(
		std::fs::read(Package_Root.join("SHA256SUMS.txt")).expect("sums bytes"),
		Sums_Bytes
	);

	// A tampered manifest is repaired from the verified object or re-emitted;
	// the package is verified again in either case.
	Write_File(&Package_Root, "BUILD.json", b"{}\n");

	let (Repaired, _, Repaired_Stage) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	let Repaired = Repaired.expect("repaired stage");

	assert!(
		Repaired.Verification.Verified,
		"{:?}",
		Repaired.Verification.Errors
	);

	assert!(matches!(
		Repaired_Stage.Cache,
		Hosted::Stage::Cache_Status::Hit | Hosted::Stage::Cache_Status::Miss
	));

	// A real input change invalidates the full package stage identity.
	Write_File(
		&Land,
		"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/index.js",
		b"module.exports = 'cocoon-updated';\n",
	);

	let (Changed, Changed_Copy, Changed_Stage) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	let Changed = Changed.expect("changed input stage");

	assert!(Changed.Verification.Verified, "{:?}", Changed.Verification.Errors);

	assert_eq!(Changed_Copy.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Changed_Copy.Why, Hosted::Stage::Why_Rebuilt::Input_Changed);

	assert_eq!(Changed_Stage.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Changed_Stage.Why, Hosted::Stage::Why_Rebuilt::Input_Changed);

	assert!(Changed_Stage.Changed);

	assert_ne!(Changed_Stage.Input_Digest, First_Stage.Input_Digest);
}

fn Package_Cache_Entries(Root: &Path) -> Vec<Hosted::Cache::Entry::Entry> {
	Hosted::Stage::Cache::Manager_Of(Root)
		.Entries()
		.into_iter()
		.filter(|Entry| {
			Cache::Namespaces
				.iter()
				.any(|Each| *Each == Entry.Namespace.as_str())
		})
		.collect()
}

static CACHE_SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn Cache_Serial() -> std::sync::MutexGuard<'static, ()> {
	CACHE_SERIAL.lock().unwrap_or_else(|Each| Each.into_inner())
}

#[test]
fn Package_Cache_Prunes_Stale_Corrupt_And_Excess_Entries() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("package-gc");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Corrupt, 0);

	// Keep excludes both package markers and reclaims entry bytes.
	let Report = Cache::Prune(
		&Land,
		Some(&[String::from("C:/elsewhere/other-package")]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Pruned, 2);

	assert!(Report.Reclaimed_Bytes > 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	// Stage re-records fresh verified markers.
	let (Again, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Again.expect("again").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A corrupt marker payload is detected and evicted; the next stage heals.
	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Corrupt_Key = Entries[0].Key().expect("entry key");

	Manager
		.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
		.expect("write corrupt payload");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert!(Report.Corrupt >= 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Recovered, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Recovered.expect("recovered").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert!(matches!(
		Manager.Read::<Hosted::Stage::Cache::Marker>(&Corrupt_Key),
		Hosted::Cache::Manager::Read::Hit(_)
	));

	// A corrupt envelope file is removed by the shared manager collection.
	let Entries = Package_Cache_Entries(&Land);

	let Key = Entries[0].Key().expect("entry key");

	let Entry_Path = Manager.Root().join(Key.Relative_Path());

	std::fs::write(&Entry_Path, b"not-a-json-envelope")
		.expect("corrupt envelope");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert!(Report.Corrupt >= 1);

	assert!(Report.Reclaimed_Bytes > 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Healed, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Healed.expect("healed").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// Removed package outputs make both markers stale and prunable.
	std::fs::remove_dir_all(Package_Root.join("app")).expect("remove app");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	let (Rebuilt, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Rebuilt.expect("rebuilt").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let A_Names: Vec<String> = Package_Cache_Entries(&Land)
		.iter()
		.map(|Entry| Entry.Name.clone())
		.collect();

	assert_eq!(A_Names.len(), 2);

	// A second package root plus the bounded cap keeps the newest entries.
	let Package_Root_B = Land.join("built/package-gc-b");

	let Source_B = Package_Source {
		Package_Root: Package_Root_B.display().to_string(),

		App_Root: Package_Root_B.join("app").display().to_string(),

		..Source.clone()
	};

	let (Second, ..) = Stage::Stage_Source_With_Decisions(&Source_B, &Plan);

	assert!(Second.expect("second package").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 4);

	// Age the first package root's markers so the bounded cap deterministically
	// evicts the oldest entries and keeps the second root's newer markers.
	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	for Entry in Package_Cache_Entries(&Land) {
		if A_Names.iter().any(|Name| Name == &Entry.Name) {
			let Key = Entry.Key().expect("first root key");

			Manager
				.Write_At(&Key, &Entry.Payload, 1)
				.expect("age first root marker");
		}
	}

	let Uncapped = Cache::Prune(&Land, None, 0);

	assert_eq!(Uncapped.Pruned, 0);

	assert_eq!(Uncapped.Kept, 4);

	assert_eq!(Package_Cache_Entries(&Land).len(), 4);

	let Report = Cache::Prune(&Land, None, 2);

	assert_eq!(Report.Pruned, 2);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 2);

	assert!(
		Remaining
			.iter()
			.all(|Entry| !A_Names.iter().any(|Name| Name == &Entry.Name))
	);

	// Tie-breaking is deterministic when Updated timestamps are equal: the cap
	// sorts by namespace/name and keeps the later namespace rows.
	let (A_Again, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(A_Again.expect("a again").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 4);

	for Entry in Package_Cache_Entries(&Land) {
		let Key = Entry.Key().expect("tie key");

		Manager.Write_At(&Key, &Entry.Payload, 1).expect("tie timestamp");
	}

	let Report = Cache::Prune(&Land, None, 2);

	assert_eq!(Report.Pruned, 2);

	let Tied = Package_Cache_Entries(&Land);

	assert_eq!(Tied.len(), 2);

	assert!(Tied.iter().all(|Entry| Entry.Namespace == Cache::Stage_Namespace));

	// A cap equal to the surviving entry count is a no-op.
	let Exact = Cache::Prune(&Land, None, 2);

	assert_eq!(Exact.Pruned, 0);

	assert_eq!(Exact.Kept, 2);

	assert_eq!(Exact.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);
}

#[test]
fn Package_Cache_Cross_Owner_Invalidation_And_Maintain() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-invalidate");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-invalidate");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert!(!Cache::Cross_Owner_Changed(&[String::from("README.md")]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"./Element/Sky/Public/product.json"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"  Element/Sky/Public/product.json  "
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element\\Maintain\\Configuration\\Source\\Build\\Resolution\\Plan.rs"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Build/Package/Stage.rs"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		".config/land/config.json"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"built/win-x64/Bundled/Bundled/debug-bundled/BUILD.json"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Configuration/Profile.rs"
	)]));

	let Empty: &[String] = &[];

	assert!(!Cache::Cross_Owner_Changed(Empty));

	assert!(!Cache::Cross_Owner_Changed(&[String::new()]));

	assert!(!Cache::Cross_Owner_Changed(&[String::from("   ")]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Mountain/Cargo.toml"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/SideCar/Cache.json"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Build/Contract/Target.rs"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Configuration.rs"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Build/Resolution.rs"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		r".config\land\config.json"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from("built/")]));

	assert!(!Cache::Cross_Owner_Changed(&[String::from(
		"Element/Sky/Public/other.json"
	)]));

	assert!(!Cache::Cross_Owner_Changed(&[String::from(
		"Element/Sky/Public/product.json.bak"
	)]));

	assert!(!Cache::Cross_Owner_Changed(&[String::from(
		"built-other/package/BUILD.json"
	)]));

	assert!(!Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Build/PackageExtra/Stage.rs"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Build/Package"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Build/Resolution"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(".config/land")]));

	assert!(Cache::Cross_Owner_Changed(&[String::from("built")]));

	assert!(Cache::Cross_Owner_Changed(&[
		String::from("README.md"),
		String::from("Element/Sky/Public/product.json"),
	]));

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Other_Key = Hosted::Cache::Key::Key::Of(
		"maintain-wind-compile",
		"keep-me",
		"producer",
		"source",
	)
	.expect("other key");

	Manager
		.Write(&Other_Key, &serde_json::json!({"keep":true}))
		.expect("write other namespace");

	assert_eq!(
		Cache::Invalidate_Cross_Owner(&Land, &[String::from("README.md")]),
		0
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert_eq!(
		Cache::Invalidate_Cross_Owner(
			&Land,
			&[
				String::from("README.md"),
				String::from("Element/Sky/Public/product.json"),
			],
		),
		2
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(
		Manager
			.Entries()
			.iter()
			.any(|Entry| Entry.Namespace == "maintain-wind-compile")
	);

	let (Again, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Again.expect("again").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Dry = Cache::Maintain(
		&Land,
		&[String::from("Element/Sky/Public/product.json")],
		true,
	);

	assert_eq!(Dry, Cache::Prune_Report::default());

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Done = Cache::Maintain(
		&Land,
		&[String::from("Element/Sky/Public/product.json")],
		false,
	);

	assert_eq!(Done.Scanned, 0);

	// The real Maintain pass folds both cross-owner invalidations (2 + 2)
	// into its prune report before the bounded prune.
	assert_eq!(Done.Invalidated, 4);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(
		Manager
			.Entries()
			.iter()
			.any(|Entry| Entry.Namespace == "maintain-wind-compile")
	);

	// Invalidation on an empty package namespace is a no-op and preserves the
	// unrelated namespace.
	assert_eq!(Cache::Invalidate(&Land), 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(
		Manager
			.Entries()
			.iter()
			.any(|Entry| Entry.Namespace == "maintain-wind-compile")
	);

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Corrupt_Object_Is_Pruned_And_Healed_On_Stage() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("package-gc-object");

	let (mut Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-object");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let Package_Root = Land.join("built/package-gc-object");

	Source.Package_Root = Package_Root.display().to_string();

	Source.App_Root = Package_Root.join("app").display().to_string();

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	// Relative and backslash Keep paths normalize to the active package root.
	let Kept_Relative = Cache::Prune(
		&Land,
		Some(&[String::from("./built/package-gc-object")]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Kept_Relative.Kept, 2);

	assert_eq!(Kept_Relative.Pruned, 0);

	let Kept_Backslash = Cache::Prune(
		&Land,
		Some(&[String::from(r".\built\package-gc-object")]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Kept_Backslash.Kept, 2);

	assert_eq!(Kept_Backslash.Pruned, 0);

	// Whitespace and a trailing slash still normalize to the active root.
	let Kept_Spaced = Cache::Prune(
		&Land,
		Some(&[format!("  {}/  ", Source.Package_Root)]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Kept_Spaced.Kept, 2);

	assert_eq!(Kept_Spaced.Pruned, 0);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Stage_Entry = Entries
		.iter()
		.find(|Entry| Entry.Namespace == Cache::Stage_Namespace)
		.expect("stage marker");

	let Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Stage_Entry.Payload.clone(),
	)
	.expect("stage marker payload");

	let Manifest_Output = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At.ends_with("BUILD.json"))
		.expect("manifest output");

	let Digest = Manifest_Output.Digest.clone();

	let Object = Hosted::Stage::Cache::Object_Path(&Manager, &Digest)
		.expect("manifest object path");

	assert!(Object.is_file(), "manifest object stored inside Land root");

	std::fs::write(&Object, b"corrupt-object").expect("corrupt object");

	// Age the unreferenced corrupt object past the shared temp/object grace so
	// the prune pass sweeps it instead of leaving it for a later collection.
	let Old =
		std::time::SystemTime::now() - std::time::Duration::from_secs(600);

	let File = std::fs::OpenOptions::new()
		.write(true)
		.open(&Object)
		.expect("open corrupt object");

	File.set_modified(Old).expect("age corrupt object");

	drop(File);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert!(Report.Corrupt >= 1);

	assert!(Report.Objects_Removed >= 1);

	let JSON = Report.To_JSON();

	assert_eq!(JSON["schema"], "Land.PackageCachePrune/1");

	assert!(JSON["objects_removed"].as_u64().unwrap_or(0) >= 1);

	assert!(!Object.exists(), "aged unreferenced corrupt object swept");

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Healed, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	let Healed = Healed.expect("healed stage");

	assert!(Healed.Verification.Verified, "{:?}", Healed.Verification.Errors);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert_eq!(
		Hosted::Digest::Bytes::Fn(
			&std::fs::read(&Object).expect("healed object")
		),
		Digest
	);

	// The checksum object is validated and healed symmetrically.
	let Entries = Package_Cache_Entries(&Land);

	let Stage_Entry = Entries
		.iter()
		.find(|Entry| Entry.Namespace == Cache::Stage_Namespace)
		.expect("stage marker");

	let Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Stage_Entry.Payload.clone(),
	)
	.expect("marker payload");

	let Sums_Output = Marker
		.Outputs
		.iter()
		.find(|Each| Each.At.ends_with("SHA256SUMS.txt"))
		.expect("sums output");

	let Sums_Digest = Sums_Output.Digest.clone();

	let Sums_Object = Hosted::Stage::Cache::Object_Path(&Manager, &Sums_Digest)
		.expect("sums object path");

	assert!(Sums_Object.is_file(), "sums object stored inside Land root");

	std::fs::write(&Sums_Object, b"corrupt-sums-object")
		.expect("corrupt sums object");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert!(Report.Corrupt >= 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Sums_Healed, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Sums_Healed.expect("sums healed stage").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert_eq!(
		Hosted::Digest::Bytes::Fn(
			&std::fs::read(&Sums_Object).expect("healed sums object")
		),
		Sums_Digest
	);
}

#[test]
fn Package_Cache_Pipeline_And_Watch_Hooks_Invalidate_Cross_Owner_Only() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("package-gc-hooks");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-hooks");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Other_Key = Hosted::Cache::Key::Key::Of(
		"maintain-wind-compile",
		"hook-keep",
		"producer",
		"source",
	)
	.expect("other key");

	Manager
		.Write(&Other_Key, &serde_json::json!({"keep":true}))
		.expect("write other namespace");

	let Other_Present = || {
		Manager
			.Entries()
			.iter()
			.any(|Entry| Entry.Namespace == "maintain-wind-compile")
	};

	// Pipeline negative control: unrelated paths leave package entries intact.
	assert_eq!(
		crate::Build::Pipeline::Invalidate_Verification(
			&Land,
			&[String::from("README.md")],
		),
		0
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert!(Other_Present());

	// Pipeline cross-owner product change invalidates only package entries; the
	// return value stays the verification-entry count (zero here).
	assert_eq!(
		crate::Build::Pipeline::Invalidate_Verification(
			&Land,
			&[String::from("Element/Sky/Public/product.json")],
		),
		0
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(Other_Present());

	let (Again, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Again.expect("again").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// Watch negative control: unrelated paths leave package entries intact.
	assert_eq!(
		crate::Build::Watch::Invalidate_Changed(
			&Land,
			&[String::from("README.md")]
		),
		0
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert!(Other_Present());

	// Watch cross-owner package source change invalidates only package entries;
	// the return value stays the verification-entry count (zero here).
	assert_eq!(
		crate::Build::Watch::Invalidate_Changed(
			&Land,
			&[String::from(
				"Element/Maintain/Configuration/Source/Build/Package/Stage.rs",
			)],
		),
		0
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(Other_Present());

	let Real = Root();

	let Watch_Plan = crate::Build::Watch::Map(
		&Real,
		&crate::Build::Watch::Batch::From_Paths(
			&Real,
			&[String::from("Element/Maintain/Configuration/Source/Gate.rs")],
		),
	)
	.expect("watch plan");

	let mut Changed_Plan = Watch_Plan.clone();

	Changed_Plan.Changed =
		vec![String::from("Element/Sky/Public/product.json")];

	assert!(!Changed_Plan.Bypasses_Cache());

	let (Before_Plan, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Before_Plan.expect("before plan").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// Dry runs and cache-bypassing plans skip package invalidation.
	assert_eq!(
		crate::Build::Watch::Invalidate_Plan(&Land, &Changed_Plan, true),
		0
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let mut Bypass_Plan = Changed_Plan.clone();

	Bypass_Plan.Full_Fallback = true;

	assert!(Bypass_Plan.Bypasses_Cache());

	assert_eq!(
		crate::Build::Watch::Invalidate_Plan(&Land, &Bypass_Plan, false),
		0
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// The post-run verification prune leaves package cache entries intact.
	let _ = crate::Build::Watch::Prune_Plan(&Land, &Changed_Plan, false);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A cached non-dry plan invalidates package entries through the hook.
	let _ = crate::Build::Watch::Invalidate_Plan(&Land, &Changed_Plan, false);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(Other_Present());
}

#[test]
fn Package_Cache_Prune_Telemetry_Invalidated_And_Bypass_Guard() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	assert!(Cache::Last_Prune().is_none());

	assert_eq!(Cache::Last_Invalidated(), 0);

	let Temp = Temp::New("package-gc-telemetry");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-telemetry");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A non-dry Maintain with an unrelated change prunes but never invalidates
	// valid markers, and records a fresh Last_Prune snapshot.
	let Kept = Cache::Maintain(&Land, &[String::from("README.md")], false);

	assert_eq!(Kept.Scanned, 2);

	assert_eq!(Kept.Kept, 2);

	assert_eq!(Kept.Pruned, 0);

	assert_eq!(Kept.Invalidated, 0);

	assert!(Cache::Last_Prune().is_some());

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert_eq!(
		Cache::Invalidate_Cross_Owner(&Land, &[String::from("README.md")]),
		0
	);

	assert_eq!(Cache::Last_Invalidated(), 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert_eq!(
		Cache::Invalidate_Cross_Owner(
			&Land,
			&[String::from("Element/Sky/Public/product.json")],
		),
		2
	);

	assert_eq!(Cache::Last_Invalidated(), 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	// A dry-run Maintain neither consumes pending invalidations nor mutates
	// the cache; Clear_Last_Prune clears only the snapshot, not pending counts.
	let Dry = Cache::Maintain(
		&Land,
		&[String::from("Element/Sky/Public/product.json")],
		true,
	);

	assert_eq!(Dry, Cache::Prune_Report::default());

	// Dry-run maintenance never clears or replaces the existing snapshot.
	assert!(Cache::Last_Prune().is_some());

	assert_eq!(Cache::Last_Invalidated(), 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	Cache::Clear_Last_Prune();

	assert!(Cache::Last_Prune().is_none());

	assert_eq!(Cache::Last_Invalidated(), 2);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 0);

	assert_eq!(Report.Invalidated, 2);

	assert_eq!(Cache::Last_Invalidated(), 0);

	assert_eq!(Cache::Last_Prune(), Some(Report.clone()));

	let JSON = Report.To_JSON();

	assert_eq!(JSON["invalidated"], 2);

	assert!(Report.Summary().contains("invalidated=2"));

	assert!(Report.Summary().contains("objects-removed=0"));

	assert!(Report.Summary().contains("reclaimed-bytes=0"));

	Cache::Reset_Prune_State();

	assert!(Cache::Last_Prune().is_none());

	assert_eq!(Cache::Last_Invalidated(), 0);

	assert!(
		crate::Performance::Metrics::Sample::Process::Fn(None, None)
			.Package_Prune
			.is_none()
	);

	// Automatic prune guard: bypass scope disables it; otherwise it matches
	// the shared cache gate.
	{
		let _Bypass = crate::Validate::Incremental::Bypass_Scope::Enter();

		assert!(!Stage::Automatic_Prune_Active());
	}

	assert_eq!(Stage::Automatic_Prune_Active(), Hosted::Cache::Enabled::Fn());
}

#[test]
fn Package_Cache_Lease_Refuses_Eviction_And_Keep_Protects() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-lease");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-lease");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// Keep the active package root: both valid markers survive.
	let Report = Cache::Prune(
		&Land,
		Some(&[Source.Package_Root.clone()]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A held lease refuses eviction; the other marker is removed and the
	// refused eviction is reported as Failed, never silently dropped.
	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Leased_Key = Entries[0].Key().expect("leased key");

	let Lease = Manager.Lease(&Leased_Key).expect("slot lease");

	let Report = Cache::Prune(
		&Land,
		Some(&[String::from("C:/elsewhere/other-package")]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Report.Failed, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	assert_eq!(Cache::Last_Prune(), Some(Report));

	// The lease-refused Failed count and Pruned count are projected through
	// Sample::Process::Fn and the package.prune-* budgets.
	let Built = crate::Performance::Metrics::Build::Fn(
		&crate::Performance::Metrics::Sample::Process::Fn(None, None),
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-failed"
		),
		Some(1)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-pruned"
		),
		Some(2)
	);

	drop(Lease);

	let Report = Cache::Prune(
		&Land,
		Some(&[String::from("C:/elsewhere/other-package")]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	// Keep never protects a marker whose package outputs are gone.
	let (Again, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Again.expect("again").Verification.Verified);

	std::fs::remove_dir_all(PathBuf::from(&Source.Package_Root).join("app"))
		.expect("remove app");

	let Report = Cache::Prune(
		&Land,
		Some(&[Source.Package_Root.clone()]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Tampered_Outputs_Pruned_And_Healed() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("package-gc-tamper");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-tamper");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// Tampered BUILD.json makes the full-stage marker stale; the copy marker
	// stays valid (app dir present) and the next stage rewrites and verifies.
	let Manifest = Package_Root.join("BUILD.json");

	let Original = std::fs::read(&Manifest).expect("read manifest");

	let mut Tampered = Original.clone();

	Tampered.extend_from_slice(b"\n");

	std::fs::write(&Manifest, &Tampered).expect("tamper manifest");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Corrupt, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Manifest_Healed, ..) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Manifest_Healed.expect("manifest healed").Verification.Verified);

	assert_eq!(
		std::fs::read(&Manifest).expect("read healed manifest"),
		Original
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// Tampered SHA256SUMS.txt makes the full-stage marker stale too.
	let Sums = Package_Root.join("SHA256SUMS.txt");

	let Original_Sums = std::fs::read(&Sums).expect("read sums");

	let mut Tampered_Sums = Original_Sums.clone();

	Tampered_Sums.extend_from_slice(b"\n");

	std::fs::write(&Sums, &Tampered_Sums).expect("tamper sums");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Sums_Healed, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Sums_Healed.expect("sums healed").Verification.Verified);

	assert_eq!(std::fs::read(&Sums).expect("read healed sums"), Original_Sums);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A missing SHA256SUMS.txt also makes the full-stage marker stale; the next
	// stage restores the original checksum bytes and verifies.
	std::fs::remove_file(&Sums).expect("remove sums");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Sums_Restored, ..) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Sums_Restored.expect("sums restored").Verification.Verified);

	assert_eq!(
		std::fs::read(&Sums).expect("read restored sums"),
		Original_Sums
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A missing BUILD.json also makes the full-stage marker stale; the next
	// stage recreates the manifest/checksum files and verifies.
	std::fs::remove_file(&Manifest).expect("remove manifest");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let Manifest_Restored = Stage::Stage_Source_With_Decisions(&Source, &Plan)
		.0
		.expect("manifest restored");

	assert!(Manifest_Restored.Verification.Verified);

	assert!(Manifest.is_file());

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A tampered app file is repaired by the next stage: the copy probe sees
	// the changed tree digest and misses; the restored app then matches the
	// recorded full-stage digest, so both markers remain valid and fresh.
	let App_File = Package_Root.join("app").join("Favicon").join("favicon.ico");

	let Original_Icon = std::fs::read(&App_File).expect("read app file");

	std::fs::write(&App_File, b"tampered-icon").expect("tamper app file");

	let (App_Healed, Copy, _Stage) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(App_Healed.expect("app healed").Verification.Verified);

	assert_eq!(
		std::fs::read(&App_File).expect("read healed app file"),
		Original_Icon
	);

	assert_eq!(Copy.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);
}

#[test]
fn Package_Cache_Clear_Last_Prune_Preserves_Pending_Invalidated() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-clear-last-prune");

	let (Source, Plan) =
		Tauri_Stage_Source(&Temp, "package-gc-clear-last-prune");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	let First_Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(First_Report.Kept, 2);

	assert_eq!(Cache::Last_Prune(), Some(First_Report));

	// Cross-owner invalidation leaves pending counts for the next prune; the
	// last-prune snapshot still holds the previous report until cleared.
	assert_eq!(
		Cache::Invalidate_Cross_Owner(
			&Land,
			&[String::from("Element/Sky/Public/product.json")],
		),
		2
	);

	assert!(Cache::Last_Prune().is_some());

	assert_eq!(Cache::Last_Invalidated(), 2);

	Cache::Clear_Last_Prune();

	assert!(Cache::Last_Prune().is_none());

	assert_eq!(Cache::Last_Invalidated(), 2);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Invalidated, 2);

	assert_eq!(Cache::Last_Invalidated(), 0);

	assert_eq!(Cache::Last_Prune(), Some(Report));

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Prune_Projects_Into_Process_Metrics() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-metrics");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-metrics");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(
		Cache::Invalidate_Cross_Owner(
			&Land,
			&[String::from("Element/Sky/Public/product.json")],
		),
		2
	);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 0);

	assert_eq!(Report.Invalidated, 2);

	// Sample::Process::Fn reads the shared Last_Prune snapshot; Build/Budget
	// project it into the Package_Prune row and package.prune-* budget values.
	let Sample = crate::Performance::Metrics::Sample::Process::Fn(None, None);

	assert_eq!(Sample.Package_Prune.as_ref(), Some(&Report));

	let Built = crate::Performance::Metrics::Build::Fn(&Sample);

	assert_eq!(Built.Package_Prune.as_ref(), Some(&Report));

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-pruned"
		),
		Some(0)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-corrupt"
		),
		Some(0)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-failed"
		),
		Some(0)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-reclaimed-bytes"
		),
		Some(0)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-invalidated"
		),
		Some(2)
	);

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Invalidate_Respects_Lease_And_Accumulates_Pending() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-invalidate-lease");

	let (Source, Plan) =
		Tauri_Stage_Source(&Temp, "package-gc-invalidate-lease");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Leased_Key = Entries[0].Key().expect("leased key");

	let Lease = Manager.Lease(&Leased_Key).expect("slot lease");

	// Cross-owner invalidation removes the unleased marker only and records
	// the evicted count for the next prune report; the leased slot survives.
	assert_eq!(
		Cache::Invalidate_Cross_Owner(
			&Land,
			&[String::from("Element/Sky/Public/product.json")],
		),
		1
	);

	assert_eq!(Cache::Last_Invalidated(), 1);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 1);

	assert_eq!(Remaining[0].Name, Leased_Key.Name);

	drop(Lease);

	assert_eq!(
		Cache::Invalidate_Cross_Owner(
			&Land,
			&[String::from("Element/Sky/Public/product.json")],
		),
		1
	);

	assert_eq!(Cache::Last_Invalidated(), 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Invalidated, 2);

	assert_eq!(Cache::Last_Invalidated(), 0);

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Prune_Preserves_Manifest_Checksum_Reuse() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("package-gc-reuse");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-reuse");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	let First = First.expect("first");

	assert!(First.Verification.Verified);

	let Manifest_Path = Package_Root.join("BUILD.json");

	let Sums_Path = Package_Root.join("SHA256SUMS.txt");

	let Manifest_Bytes = std::fs::read(&Manifest_Path).expect("read manifest");

	let Sums_Bytes = std::fs::read(&Sums_Path).expect("read sums");

	let Manifest_Modified = std::fs::metadata(&Manifest_Path)
		.expect("manifest metadata")
		.modified()
		.expect("manifest modified");

	let Sums_Modified = std::fs::metadata(&Sums_Path)
		.expect("sums metadata")
		.modified()
		.expect("sums modified");

	// Evict both package markers; manifest and checksum outputs stay untouched.
	let Report = Cache::Prune(
		&Land,
		Some(&[String::from("C:/elsewhere/other-package")]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	// The next stage rebuilds the markers but reuses BUILD.json and
	// SHA256SUMS.txt bytes (including Created_At) through write-if-changed.
	let (Second, Copy, Stage_Decision) =
		Stage::Stage_Source_With_Decisions(&Source, &Plan);

	let Second = Second.expect("second");

	assert!(Second.Verification.Verified);

	assert_eq!(Copy.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Stage_Decision.Cache, Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert_eq!(Second.Manifest.Created_At, First.Manifest.Created_At);

	assert_eq!(Second.Manifest_SHA256, First.Manifest_SHA256);

	assert_eq!(Second.Sums_SHA256, First.Sums_SHA256);

	assert_eq!(
		std::fs::read(&Manifest_Path).expect("read reused manifest"),
		Manifest_Bytes
	);

	assert_eq!(
		std::fs::read(&Sums_Path).expect("read reused sums"),
		Sums_Bytes
	);

	assert_eq!(
		std::fs::metadata(&Manifest_Path)
			.expect("manifest metadata")
			.modified()
			.expect("manifest modified"),
		Manifest_Modified
	);

	assert_eq!(
		std::fs::metadata(&Sums_Path)
			.expect("sums metadata")
			.modified()
			.expect("sums modified"),
		Sums_Modified
	);
}

#[test]
fn Package_Cache_Lease_Refuses_Corrupt_Marker_Eviction() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-corrupt-lease");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-corrupt-lease");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Corrupt_Key = Entries[0].Key().expect("corrupt key");

	Manager
		.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
		.expect("write corrupt payload");

	let Lease = Manager.Lease(&Corrupt_Key).expect("slot lease");

	// A leased corrupt payload is counted as Corrupt but its refused eviction
	// is reported as Failed; the valid marker is kept.
	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Corrupt, 1);

	assert_eq!(Report.Failed, 1);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert_eq!(Cache::Last_Prune(), Some(Report));

	drop(Lease);

	// After the lease is released the corrupt marker is evicted cleanly.
	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Corrupt, 1);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Prune_With_Dead_Extra_Predicate() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-extra-dead");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-extra-dead");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Other_Key = Hosted::Cache::Key::Key::Of(
		"maintain-wind-compile",
		"extra-keep",
		"producer",
		"source",
	)
	.expect("other key");

	Manager
		.Write(&Other_Key, &serde_json::json!({"keep":true}))
		.expect("write other namespace");

	// Owner-supplied dead rows are evicted in the same pass as stale/corrupt
	// rows even when Keep names the active root; the copy marker stays,
	// non-package namespaces are never matched by the Extra predicate, and the
	// next stage records a fresh stage marker.
	let Extra = |Entry: &Hosted::Cache::Entry::Entry| {
		Entry.Namespace == Cache::Stage_Namespace
			|| Entry.Namespace == "maintain-wind-compile"
	};

	let Extra_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Extra;

	let Report = Cache::Prune_With_Dead(
		&Land,
		Some(&[Source.Package_Root.clone()]),
		Cache::Maximum_Entries,
		Some(Extra_Ref),
	);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.Failed, 0);

	assert!(Cache::Last_Prune().is_some());

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 1);

	assert_eq!(Remaining[0].Namespace, Cache::Copy_Namespace);

	assert!(
		Manager
			.Entries()
			.iter()
			.any(|Entry| Entry.Namespace == "maintain-wind-compile")
	);

	let (Second, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Second.expect("second").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert!(
		Manager
			.Entries()
			.iter()
			.any(|Entry| Entry.Namespace == "maintain-wind-compile")
	);

	// An Extra predicate that never matches leaves both valid markers intact.
	let Never = |_: &Hosted::Cache::Entry::Entry| false;

	let Never_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Never;

	let Report = Cache::Prune_With_Dead(
		&Land,
		None,
		Cache::Maximum_Entries,
		Some(Never_Ref),
	);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// An Extra predicate matching every row still evicts only package markers
	// (both valid markers) and never the unrelated namespace.
	let All = |_: &Hosted::Cache::Entry::Entry| true;

	let All_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &All;

	let Report = Cache::Prune_With_Dead(
		&Land,
		None,
		Cache::Maximum_Entries,
		Some(All_Ref),
	);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(
		Manager
			.Entries()
			.iter()
			.any(|Entry| Entry.Namespace == "maintain-wind-compile")
	);

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Run_Automatic_Prune_Records_Snapshot_And_Respects_Bypass() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-auto-prune");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-auto-prune");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert!(Cache::Last_Prune().is_none());

	// The automatic hook called by Stage_Package runs the bounded prune and
	// records a fresh Last_Prune snapshot (Scanned 2 / Kept 2).
	Stage::Run_Automatic_Prune(&Land);

	let Report = Cache::Last_Prune().expect("automatic prune snapshot");

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A full/release/forced bypass scope skips the automatic prune entirely and
	// leaves no fresh snapshot.
	Cache::Clear_Last_Prune();

	{
		let _Outer = crate::Validate::Incremental::Bypass_Scope::Enter();

		{
			let _Inner = crate::Validate::Incremental::Bypass_Scope::Enter();

			Stage::Run_Automatic_Prune(&Land);

			assert!(Cache::Last_Prune().is_none());
		}

		// Leaving the inner scope keeps bypass active at depth 1.
		Stage::Run_Automatic_Prune(&Land);

		assert!(Cache::Last_Prune().is_none());

		assert_eq!(Package_Cache_Entries(&Land).len(), 2);
	}

	assert_eq!(Stage::Automatic_Prune_Active(), Hosted::Cache::Enabled::Fn());

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Prune_Counts_Payload_And_Envelope_Corruption_Together() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-corrupt-both");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-corrupt-both");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Payload_Key = Entries[0].Key().expect("payload key");

	Manager
		.Write(&Payload_Key, &serde_json::json!({"Schema":"corrupt"}))
		.expect("write corrupt payload");

	let Envelope_Key = Entries[1].Key().expect("envelope key");

	let Envelope_Path = Manager.Root().join(Envelope_Key.Relative_Path());

	std::fs::write(&Envelope_Path, b"not-a-json-envelope")
		.expect("corrupt envelope");

	// Payload corruption is counted in Scanned/Corrupt and evicted through the
	// dead-row pass; envelope corruption is removed by the shared manager
	// collection and counted in Corrupt without inflating Kept.
	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 1);

	assert_eq!(Report.Corrupt, 2);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Reclaimed_Bytes > 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Maintain_Unrelated_Prunes_Stale_Without_Invalidating() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-maintain-stale");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-maintain-stale");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manifest = Package_Root.join("BUILD.json");

	let mut Bytes = std::fs::read(&Manifest).expect("read manifest");

	Bytes.extend_from_slice(b"\n");

	std::fs::write(&Manifest, &Bytes).expect("tamper manifest");

	// Unrelated Maintain prunes the stale stage marker without invalidating the
	// valid copy marker; the next stage heals the manifest and re-records.
	let Report = Cache::Maintain(&Land, &[String::from("README.md")], false);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.Invalidated, 0);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 1);

	assert_eq!(Remaining[0].Namespace, Cache::Copy_Namespace);

	assert_eq!(Cache::Last_Invalidated(), 0);

	let (Healed, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Healed.expect("healed").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Prune_Evicts_Shape_Invalid_Markers() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-shape");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-shape");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Digest = "a".repeat(64);

	// Valid envelope, schema and output digest, but a copy marker whose output
	// is not an app directory and a stage marker with the wrong output count.
	let Copy_Output = Hosted::Stage::Cache::Output {
		At: String::from("elsewhere/not-app"),

		Digest: Digest.clone(),
	};

	let Copy_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Copy"),

		Generator: String::from("Maintain.Package.Copy@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Copy_Output.clone()
		]),

		Outputs: vec![Copy_Output],
	};

	let Copy_Key = Hosted::Cache::Key::Key::Of(
		Cache::Copy_Namespace,
		"malformed-copy-shape",
		"producer",
		"source",
	)
	.expect("copy shape key");

	Manager
		.Write(&Copy_Key, &Copy_Marker)
		.expect("write malformed copy marker");

	let Stage_Output = Hosted::Stage::Cache::Output {
		At: String::from("elsewhere/BUILD.json"),

		Digest: Digest.clone(),
	};

	let Stage_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Stage_Output.clone()
		]),

		Outputs: vec![Stage_Output],
	};

	let Stage_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-stage-shape",
		"producer",
		"source",
	)
	.expect("stage shape key");

	Manager
		.Write(&Stage_Key, &Stage_Marker)
		.expect("write malformed stage marker");

	// Non-canonical output digest and a stage marker whose app output is not
	// under its package root are also shape-invalid.
	let Bad_Digest_Output = Hosted::Stage::Cache::Output {
		At: String::from("pkg/app"),

		Digest: String::from("short"),
	};

	let Bad_Digest_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Copy"),

		Generator: String::from("Maintain.Package.Copy@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Bad_Digest_Output.clone(),
		]),

		Outputs: vec![Bad_Digest_Output],
	};

	let Bad_Digest_Key = Hosted::Cache::Key::Key::Of(
		Cache::Copy_Namespace,
		"malformed-copy-digest",
		"producer",
		"source",
	)
	.expect("bad digest key");

	Manager
		.Write(&Bad_Digest_Key, &Bad_Digest_Marker)
		.expect("write malformed digest marker");

	let Bad_App_Outputs = vec![
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/BUILD.json"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/SHA256SUMS.txt"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("elsewhere/app"),

			Digest: Digest.clone(),
		},
	];

	let Bad_App_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Bad_App_Outputs),

		Outputs: Bad_App_Outputs,
	};

	let Bad_App_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-stage-app",
		"producer",
		"source",
	)
	.expect("bad app key");

	Manager
		.Write(&Bad_App_Key, &Bad_App_Marker)
		.expect("write malformed app marker");

	// Empty generator identity and a stage marker whose sums file is outside
	// the package root are also shape-invalid.
	let Empty_Generator_Output = Hosted::Stage::Cache::Output {
		At: String::from("pkg/app"),

		Digest: Digest.clone(),
	};

	let Empty_Generator_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Copy"),

		Generator: String::new(),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Empty_Generator_Output.clone(),
		]),

		Outputs: vec![Empty_Generator_Output],
	};

	let Empty_Generator_Key = Hosted::Cache::Key::Key::Of(
		Cache::Copy_Namespace,
		"malformed-empty-generator",
		"producer",
		"source",
	)
	.expect("empty generator key");

	Manager
		.Write(&Empty_Generator_Key, &Empty_Generator_Marker)
		.expect("write empty generator marker");

	let Bad_Sums_Outputs = vec![
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/BUILD.json"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("other/SHA256SUMS.txt"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/app"),

			Digest: Digest.clone(),
		},
	];

	let Bad_Sums_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Bad_Sums_Outputs),

		Outputs: Bad_Sums_Outputs,
	};

	let Bad_Sums_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-stage-sums",
		"producer",
		"source",
	)
	.expect("bad sums key");

	Manager
		.Write(&Bad_Sums_Key, &Bad_Sums_Marker)
		.expect("write bad sums marker");

	// A copy-namespace marker recording the stage identity is shape-invalid.
	let Wrong_Stage_Output = Hosted::Stage::Cache::Output {
		At: String::from("pkg/app"),

		Digest: Digest.clone(),
	};

	let Wrong_Stage_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Wrong_Stage_Output.clone(),
		]),

		Outputs: vec![Wrong_Stage_Output],
	};

	let Wrong_Stage_Key = Hosted::Cache::Key::Key::Of(
		Cache::Copy_Namespace,
		"malformed-wrong-stage",
		"producer",
		"source",
	)
	.expect("wrong stage key");

	Manager
		.Write(&Wrong_Stage_Key, &Wrong_Stage_Marker)
		.expect("write wrong stage marker");

	// A stage marker repeating BUILD.json is shape-invalid.
	let Duplicate_Outputs = vec![
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/BUILD.json"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/BUILD.json"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/app"),

			Digest: Digest.clone(),
		},
	];

	let Duplicate_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Duplicate_Outputs),

		Outputs: Duplicate_Outputs,
	};

	let Duplicate_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-duplicate-output",
		"producer",
		"source",
	)
	.expect("duplicate output key");

	Manager
		.Write(&Duplicate_Key, &Duplicate_Marker)
		.expect("write duplicate output marker");

	// A copy marker with an empty input identity is shape-invalid.
	let Empty_Input_Output = Hosted::Stage::Cache::Output {
		At: String::from("pkg/app"),

		Digest: Digest.clone(),
	};

	let Empty_Input_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Copy"),

		Generator: String::from("Maintain.Package.Copy@1"),

		Input_Digest: String::new(),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Empty_Input_Output.clone(),
		]),

		Outputs: vec![Empty_Input_Output],
	};

	let Empty_Input_Key = Hosted::Cache::Key::Key::Of(
		Cache::Copy_Namespace,
		"malformed-empty-input",
		"producer",
		"source",
	)
	.expect("empty input key");

	Manager
		.Write(&Empty_Input_Key, &Empty_Input_Marker)
		.expect("write empty input marker");

	// Empty configuration identity and a copy identity recorded in the stage
	// namespace are also shape-invalid.
	let Empty_Config_Output = Hosted::Stage::Cache::Output {
		At: String::from("pkg/app"),

		Digest: Digest.clone(),
	};

	let Empty_Config_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Copy"),

		Generator: String::from("Maintain.Package.Copy@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::new(),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Empty_Config_Output.clone(),
		]),

		Outputs: vec![Empty_Config_Output],
	};

	let Empty_Config_Key = Hosted::Cache::Key::Key::Of(
		Cache::Copy_Namespace,
		"malformed-empty-config",
		"producer",
		"source",
	)
	.expect("empty config key");

	Manager
		.Write(&Empty_Config_Key, &Empty_Config_Marker)
		.expect("write empty config marker");

	let Wrong_Stage_Space_Output = Hosted::Stage::Cache::Output {
		At: String::from("pkg/app"),

		Digest: Digest.clone(),
	};

	let Wrong_Stage_Space_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Copy"),

		Generator: String::from("Maintain.Package.Copy@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Wrong_Stage_Space_Output.clone(),
		]),

		Outputs: vec![Wrong_Stage_Space_Output],
	};

	let Wrong_Stage_Space_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-stage-copy-stage",
		"producer",
		"source",
	)
	.expect("stage copy stage key");

	Manager
		.Write(&Wrong_Stage_Space_Key, &Wrong_Stage_Space_Marker)
		.expect("write stage copy stage marker");

	// A stage marker with an unknown output file name is shape-invalid.
	let Unknown_Outputs = vec![
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/BUILD.json"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/SHA256SUMS.txt"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/other.txt"),

			Digest: Digest.clone(),
		},
	];

	let Unknown_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Unknown_Outputs),

		Outputs: Unknown_Outputs,
	};

	let Unknown_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-unknown-output",
		"producer",
		"source",
	)
	.expect("unknown output key");

	Manager
		.Write(&Unknown_Key, &Unknown_Marker)
		.expect("write unknown output marker");

	// A stage marker repeating the app output is shape-invalid.
	let Duplicate_App_Outputs = vec![
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/BUILD.json"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/app"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/app"),

			Digest: Digest.clone(),
		},
	];

	let Duplicate_App_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(
			&Duplicate_App_Outputs,
		),

		Outputs: Duplicate_App_Outputs,
	};

	let Duplicate_App_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-duplicate-app",
		"producer",
		"source",
	)
	.expect("duplicate app key");

	Manager
		.Write(&Duplicate_App_Key, &Duplicate_App_Marker)
		.expect("write duplicate app marker");

	// A stage marker repeating SHA256SUMS.txt and a copy marker with a bare
	// relative `app` output are also shape-invalid.
	let Duplicate_Sums_Outputs = vec![
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/BUILD.json"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/SHA256SUMS.txt"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/SHA256SUMS.txt"),

			Digest: Digest.clone(),
		},
	];

	let Duplicate_Sums_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(
			&Duplicate_Sums_Outputs,
		),

		Outputs: Duplicate_Sums_Outputs,
	};

	let Duplicate_Sums_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-duplicate-sums",
		"producer",
		"source",
	)
	.expect("duplicate sums key");

	Manager
		.Write(&Duplicate_Sums_Key, &Duplicate_Sums_Marker)
		.expect("write duplicate sums marker");

	let Relative_App_Output = Hosted::Stage::Cache::Output {
		At: String::from("app"),

		Digest: Digest.clone(),
	};

	let Relative_App_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Copy"),

		Generator: String::from("Maintain.Package.Copy@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Relative_App_Output.clone(),
		]),

		Outputs: vec![Relative_App_Output],
	};

	let Relative_App_Key = Hosted::Cache::Key::Key::Of(
		Cache::Copy_Namespace,
		"malformed-relative-app",
		"producer",
		"source",
	)
	.expect("relative app key");

	Manager
		.Write(&Relative_App_Key, &Relative_App_Marker)
		.expect("write relative app marker");

	assert_eq!(Package_Cache_Entries(&Land).len(), 17);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 17);

	assert_eq!(Report.Corrupt, 15);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Failed, 0);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 2);

	assert!(Remaining.iter().all(|Entry| {
		Entry.Name != "malformed-copy-shape"
			&& Entry.Name != "malformed-stage-shape"
			&& Entry.Name != "malformed-copy-digest"
			&& Entry.Name != "malformed-stage-app"
			&& Entry.Name != "malformed-empty-generator"
			&& Entry.Name != "malformed-stage-sums"
			&& Entry.Name != "malformed-wrong-stage"
			&& Entry.Name != "malformed-duplicate-output"
			&& Entry.Name != "malformed-empty-input"
			&& Entry.Name != "malformed-empty-config"
			&& Entry.Name != "malformed-stage-copy-stage"
			&& Entry.Name != "malformed-unknown-output"
			&& Entry.Name != "malformed-duplicate-app"
			&& Entry.Name != "malformed-duplicate-sums"
			&& Entry.Name != "malformed-relative-app"
	}));

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Prune_Combines_Pruned_And_Corrupt_Accounting() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-pruned-corrupt");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-pruned-corrupt");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Copy_Entry = Entries
		.iter()
		.find(|Entry| Entry.Namespace == Cache::Copy_Namespace)
		.expect("copy marker");

	let Copy_Key = Copy_Entry.Key().expect("copy key");

	Manager
		.Write(&Copy_Key, &serde_json::json!({"Schema":"corrupt"}))
		.expect("write corrupt payload");

	// Tampering BUILD.json makes the remaining full-stage marker stale, so one
	// victim is corrupt and one is pruned in the same pass.
	let Manifest = Package_Root.join("BUILD.json");

	let mut Bytes = std::fs::read(&Manifest).expect("read manifest");

	Bytes.extend_from_slice(b"\n");

	std::fs::write(&Manifest, &Bytes).expect("tamper manifest");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Corrupt, 1);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	let Summary = Report.Summary();

	assert!(Summary.contains("scanned=2"));

	assert!(Summary.contains("pruned=1"));

	assert!(Summary.contains("corrupt=1"));

	assert!(Summary.contains("kept=0"));

	assert_eq!(Cache::Last_Prune(), Some(Report));

	// Nonzero Pruned/Corrupt results from a real prune project through
	// Sample::Process::Fn and Build into the package.prune-* budgets.
	let Built = crate::Performance::Metrics::Build::Fn(
		&crate::Performance::Metrics::Sample::Process::Fn(None, None),
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-pruned"
		),
		Some(1)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-corrupt"
		),
		Some(1)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Built,
			"package.prune-invalidated"
		),
		Some(0)
	);

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Invalidate_Is_Noop_Under_Bypass_Scope() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-bypass-invalidate");

	let (Source, Plan) =
		Tauri_Stage_Source(&Temp, "package-gc-bypass-invalidate");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let First_Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(First_Report.Kept, 2);

	assert!(Cache::Last_Prune().is_some());

	// Produce one pending invalidation while keeping one leased marker, so the
	// bypass no-op can prove pending counts and entries survive while only the
	// last-prune snapshot is cleared.
	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Leased_Key = Entries[0].Key().expect("leased key");

	let Lease = Manager.Lease(&Leased_Key).expect("slot lease");

	assert_eq!(
		Cache::Invalidate_Cross_Owner(
			&Land,
			&[String::from("Element/Sky/Public/product.json")],
		),
		1
	);

	assert_eq!(Cache::Last_Invalidated(), 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	assert!(Cache::Last_Prune().is_some());

	drop(Lease);

	{
		let _Outer = crate::Validate::Incremental::Bypass_Scope::Enter();

		// DryRun inside bypass preserves the existing Last_Prune snapshot; the
		// bypass no-op clears it only on non-dry maintenance paths.
		assert_eq!(
			Cache::Maintain(
				&Land,
				&[String::from("Element/Sky/Public/product.json")],
				true,
			),
			Cache::Prune_Report::default()
		);

		assert!(Cache::Last_Prune().is_some());

		assert_eq!(Package_Cache_Entries(&Land).len(), 1);

		assert_eq!(Cache::Last_Invalidated(), 1);

		{
			let _Inner = crate::Validate::Incremental::Bypass_Scope::Enter();

			assert_eq!(Cache::Invalidate(&Land), 0);
		}

		// Leaving the inner scope keeps bypass active at depth 1.
		assert_eq!(Cache::Invalidate(&Land), 0);

		assert_eq!(
			Cache::Invalidate_Cross_Owner(
				&Land,
				&[String::from("Element/Sky/Public/product.json")],
			),
			0
		);

		assert_eq!(
			Cache::Maintain(
				&Land,
				&[String::from("Element/Sky/Public/product.json")],
				false,
			),
			Cache::Prune_Report::default()
		);

		assert_eq!(Package_Cache_Entries(&Land).len(), 1);

		assert_eq!(Cache::Last_Invalidated(), 1);

		assert_eq!(
			Cache::Invalidate_Cross_Owner(&Land, &[String::from("README.md")]),
			0
		);

		assert!(Cache::Last_Prune().is_none());
	}

	// Outside bypass the remaining marker is evicted and pending counts fold
	// into the next prune report (1 + 1 = 2).
	assert_eq!(Cache::Invalidate(&Land), 1);

	assert_eq!(Cache::Last_Invalidated(), 2);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Invalidated, 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Prune_Is_Noop_Under_Bypass_Scope() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-bypass-prune");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-bypass-prune");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let First_Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(First_Report.Kept, 2);

	assert!(Cache::Last_Prune().is_some());

	// Leave one pending invalidation and one corrupt payload marker so a real
	// prune would evict and report it; bypass must do neither.
	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Leased_Key = Entries[0].Key().expect("leased key");

	let Lease = Manager.Lease(&Leased_Key).expect("slot lease");

	assert_eq!(
		Cache::Invalidate_Cross_Owner(
			&Land,
			&[String::from("Element/Sky/Public/product.json")],
		),
		1
	);

	drop(Lease);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 1);

	let Remaining_Key = Remaining[0].Key().expect("remaining key");

	Manager
		.Write(&Remaining_Key, &serde_json::json!({"Schema":"corrupt"}))
		.expect("write corrupt payload");

	assert_eq!(Cache::Last_Invalidated(), 1);

	assert!(Cache::Last_Prune().is_some());

	{
		let _Outer = crate::Validate::Incremental::Bypass_Scope::Enter();

		{
			let _Inner = crate::Validate::Incremental::Bypass_Scope::Enter();

			assert_eq!(
				Cache::Prune(&Land, None, Cache::Maximum_Entries),
				Cache::Prune_Report::default()
			);
		}

		// Leaving the inner scope keeps bypass active at depth 1.
		assert_eq!(
			Cache::Prune(&Land, None, Cache::Maximum_Entries),
			Cache::Prune_Report::default()
		);

		let Dead = |_: &Hosted::Cache::Entry::Entry| true;

		let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

		assert_eq!(
			Cache::Prune_With_Dead(
				&Land,
				None,
				Cache::Maximum_Entries,
				Some(Dead_Ref),
			),
			Cache::Prune_Report::default()
		);

		assert_eq!(Package_Cache_Entries(&Land).len(), 1);

		assert_eq!(Cache::Last_Invalidated(), 1);

		assert!(Cache::Last_Prune().is_none());
	}

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 1);

	assert_eq!(Report.Corrupt, 1);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Report.Invalidated, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert_eq!(Cache::Last_Invalidated(), 0);

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Keep_Selects_Active_Package_Roots() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-keep-roots");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-keep-roots");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	let A_Names: Vec<String> = Package_Cache_Entries(&Land)
		.iter()
		.map(|Entry| Entry.Name.clone())
		.collect();

	assert_eq!(A_Names.len(), 2);

	let Package_Root_B = Land.join("built/package-gc-keep-roots-b");

	let Source_B = Package_Source {
		Package_Root: Package_Root_B.display().to_string(),

		App_Root: Package_Root_B.join("app").display().to_string(),
		..Source.clone()
	};

	let (Second, ..) = Stage::Stage_Source_With_Decisions(&Source_B, &Plan);

	assert!(Second.expect("second").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 4);

	// Keep naming both active roots protects all four markers.
	let Both = Cache::Prune(
		&Land,
		Some(&[
			Source.Package_Root.clone(),
			Package_Root_B.display().to_string(),
		]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Both.Scanned, 4);

	assert_eq!(Both.Pruned, 0);

	assert_eq!(Both.Kept, 4);

	assert_eq!(Both.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 4);

	// Keep selects only the first package root: the second root's valid markers
	// are evicted while the first root's markers survive and entry bytes are
	// reclaimed.
	let Report = Cache::Prune(
		&Land,
		Some(&[Source.Package_Root.clone()]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Scanned, 4);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Reclaimed_Bytes > 0);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 2);

	assert!(
		Remaining
			.iter()
			.all(|Entry| A_Names.iter().any(|Name| Name == &Entry.Name))
	);

	// The bounded cap applies after Keep filtering: keeping only the first root
	// with cap=1 prunes one of its two survivors deterministically (copy
	// namespace sorts before stage namespace at equal Updated).
	let Report = Cache::Prune(&Land, Some(&[Source.Package_Root.clone()]), 1);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.Failed, 0);

	let Capped = Package_Cache_Entries(&Land);

	assert_eq!(Capped.len(), 1);

	assert_eq!(Capped[0].Namespace, Cache::Stage_Namespace);

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Keep_Prunes_Stale_Active_Root_And_Keeps_Valid_Root() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-keep-stale-root");

	let (Source, Plan) =
		Tauri_Stage_Source(&Temp, "package-gc-keep-stale-root");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	let A_Names: Vec<String> = Package_Cache_Entries(&Land)
		.iter()
		.map(|Entry| Entry.Name.clone())
		.collect();

	assert_eq!(A_Names.len(), 2);

	let Package_Root_B = Land.join("built/package-gc-keep-stale-root-b");

	let Source_B = Package_Source {
		Package_Root: Package_Root_B.display().to_string(),

		App_Root: Package_Root_B.join("app").display().to_string(),
		..Source.clone()
	};

	let (Second, ..) = Stage::Stage_Source_With_Decisions(&Source_B, &Plan);

	assert!(Second.expect("second").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 4);

	// Keeping both roots does not protect the first root's markers once its app
	// output is gone; the second root's valid markers survive.
	std::fs::remove_dir_all(PathBuf::from(&Source.Package_Root).join("app"))
		.expect("remove app");

	let Report = Cache::Prune(
		&Land,
		Some(&[
			Source.Package_Root.clone(),
			Package_Root_B.display().to_string(),
		]),
		Cache::Maximum_Entries,
	);

	assert_eq!(Report.Scanned, 4);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Failed, 0);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 2);

	assert!(
		Remaining
			.iter()
			.all(|Entry| !A_Names.iter().any(|Name| Name == &Entry.Name))
	);

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Prune_With_Dead_Extra_Then_Cap() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-extra-cap");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-extra-cap");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Package_Root_B = Land.join("built/package-gc-extra-cap-b");

	let Source_B = Package_Source {
		Package_Root: Package_Root_B.display().to_string(),

		App_Root: Package_Root_B.join("app").display().to_string(),
		..Source.clone()
	};

	let (Second, ..) = Stage::Stage_Source_With_Decisions(&Source_B, &Plan);

	assert!(Second.expect("second").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 4);

	// Extra evicts both copy markers first; the cap then applies to the two
	// remaining stage markers and keeps only one.
	let Extra = |Entry: &Hosted::Cache::Entry::Entry| {
		Entry.Namespace == Cache::Copy_Namespace
	};

	let Extra_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Extra;

	let Report = Cache::Prune_With_Dead(&Land, None, 1, Some(Extra_Ref));

	assert_eq!(Report.Scanned, 4);

	assert_eq!(Report.Pruned, 3);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.Failed, 0);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 1);

	assert_eq!(Remaining[0].Namespace, Cache::Stage_Namespace);

	Cache::Reset_Prune_State();
}

#[test]
fn Package_Cache_Prune_With_Dead_Extra_Respects_Lease() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-extra-lease");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-extra-lease");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Entries = Package_Cache_Entries(&Land);

	let Leased_Key = Entries[0].Key().expect("leased key");

	let Lease = Manager.Lease(&Leased_Key).expect("slot lease");

	let All = |_: &Hosted::Cache::Entry::Entry| true;

	let All_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &All;

	// Extra selects both markers, but the held lease refuses one eviction; the
	// refused row is reported as Failed and survives until the lease is
	// dropped.
	let Report = Cache::Prune_With_Dead(
		&Land,
		None,
		Cache::Maximum_Entries,
		Some(All_Ref),
	);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	drop(Lease);

	let Report = Cache::Prune_With_Dead(
		&Land,
		None,
		Cache::Maximum_Entries,
		Some(All_Ref),
	);

	assert_eq!(Report.Scanned, 1);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	Cache::Reset_Prune_State();
}

fn Create_Symlink_File(From: &Path, To: &Path) -> bool {
	#[cfg(unix)]
	{
		std::os::unix::fs::symlink(From, To).is_ok()
	}

	#[cfg(windows)]
	{
		std::os::windows::fs::symlink_file(From, To).is_ok()
	}

	#[cfg(not(any(unix, windows)))]
	{
		let _ = (From, To);

		false
	}
}

fn Create_Symlink_Dir(From: &Path, To: &Path) -> bool {
	#[cfg(unix)]
	{
		std::os::unix::fs::symlink(From, To).is_ok()
	}

	#[cfg(windows)]
	{
		std::os::windows::fs::symlink_dir(From, To).is_ok()
	}

	#[cfg(not(any(unix, windows)))]
	{
		let _ = (From, To);

		false
	}
}

/// Large padded manifest and checksum files stream through Verify, Ledger and
/// Probe with the same stamps, identity and verification result.
#[test]
fn Streams_Large_Manifest_And_Sums_Through_Verify_Ledger_And_Probe() {
	let (Temp, _Facts, Manifest) = Fixture("large-stream");

	Emit::Write_Manifest(&Manifest).expect("write manifest");

	let Manifest_Path = Temp.Path.join("BUILD.json");

	let mut Bytes = std::fs::read(&Manifest_Path).expect("read BUILD.json");

	Bytes.extend(std::iter::repeat(b' ').take(200_000));

	std::fs::write(&Manifest_Path, &Bytes).expect("write padded BUILD.json");

	let New_Digest = Checksum::Digest(&Bytes);

	let Sums_Path = Temp.Path.join("SHA256SUMS.txt");

	let Sums = std::fs::read_to_string(&Sums_Path).expect("read sums");

	let (_, Rest) = Sums.split_once("  BUILD.json\n").expect("build row");

	let Updated = format!("{New_Digest}  BUILD.json\n{Rest}");

	std::fs::write(&Sums_Path, &Updated).expect("write updated sums");

	let Report = Verify::Verify_Package(&Temp.Path);

	assert!(Report.Verified, "errors: {:?}", Report.Errors);

	let Stamp = Report.Build_JSON.as_ref().expect("build stamp");

	assert_eq!(Stamp.Bytes, Bytes.len() as u64);

	assert_eq!(Stamp.SHA256, New_Digest);

	let Projection =
		Ledger::Project_Ledger(&Temp.Path, false).expect("ledger projection");

	let Row = &Projection.Artifacts[0];

	let Ledger_Stamp = Row.Build_JSON.as_ref().expect("ledger build stamp");

	assert_eq!(Ledger_Stamp.Bytes, Bytes.len() as u64);

	assert_eq!(Ledger_Stamp.SHA256, New_Digest);

	assert_eq!(
		Row.Identity.as_ref().expect("identity").Profile,
		"debug-bundled"
	);

	let Report_JSON =
		serde_json::to_string(&Report).expect("verify report JSON");

	let Outcome = super::Probe::Probe_Package(&Temp.Path, &Report_JSON);

	assert!(Outcome.Passed, "findings: {:?}", Outcome.Findings);

	assert_eq!(
		Outcome.Packaged_Manifest_SHA256.as_deref(),
		Some(New_Digest.as_str())
	);

	let (Sums_Temp, _Sums_Facts, Sums_Manifest) = Fixture("large-sums");

	Emit::Write_Manifest(&Sums_Manifest).expect("write sums manifest");

	let Sums_Path = Sums_Temp.Path.join("SHA256SUMS.txt");

	let Original = std::fs::read(&Sums_Path).expect("read sums");

	let Original_Lines =
		Original.iter().filter(|Each| **Each == b'\n').count() as u64;

	let mut Padded = Original.clone();

	Padded.extend(std::iter::repeat(b'\n').take(200_000));

	std::fs::write(&Sums_Path, &Padded).expect("write padded sums");

	let Projection =
		Ledger::Project_Ledger(&Sums_Temp.Path, false).expect("ledger sums");

	let Stamped =
		Projection.Artifacts[0].SHA256_Sums.as_ref().expect("sums stamp");

	assert_eq!(Stamped.Bytes, Padded.len() as u64);

	assert_eq!(Stamped.SHA256, Checksum::Digest(&Padded));

	assert_eq!(Stamped.Lines, Original_Lines + 200_000);
}
