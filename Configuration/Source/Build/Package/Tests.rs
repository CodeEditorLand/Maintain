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
	Path:PathBuf,
}

impl Temp {
	fn New(Name:&str) -> Self {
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

	fn Write(&self, Relative:&str, Bytes:&[u8]) {
		Write_File(&self.Path, Relative, Bytes);
	}
}

impl Drop for Temp {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Path); }
}

fn Write_File(Base:&Path, Relative:&str, Bytes:&[u8]) {
	let Full = Base.join(Relative);

	if let Some(Parent) = Full.parent() {
		std::fs::create_dir_all(Parent).expect("create fixture parent");
	}

	std::fs::write(&Full, Bytes).expect("write fixture");
}

fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

fn Empty_Configuration() -> crate::Configuration::Struct {
	crate::Configuration::Struct {
		Binary:None,

		BuildCommands:None,

		CLI:None,

		EnvironmentPrefixes:None,

		EnvironmentVariables:None,

		Features:None,

		Profiles:BBTreeMap::new(),

		Templates:None,

		Version:String::from("1"),

		Workbench:None,
	}
}

fn Tauri_Node_Facts() -> Node_Facts {
	Node_Facts {
		Name:String::from("node.exe"),

		Source:String::from(
			"Element/SideCar/x86_64-pc-windows-msvc/NODE/24/node.exe",
		),

		Source_Version_Directory:String::from(
			"Element/SideCar/x86_64-pc-windows-msvc/NODE/24",
		),

		Version:String::from("v24.24.0"),
	}
}

fn Facts(Temp:&Temp) -> Package_Source {
	Package_Source {
		Land_Root:Temp.Path.display().to_string(),

		Build_Kind:String::from("product"),

		Source:String::from("Tauri"),

		Variant:String::from("Bundled"),

		Flavor:String::from("Bundled"),

		Profile:String::from("debug-bundled"),

		Target:String::from("debug"),

		Commit:String::from("0123456789abcdef0123456789abcdef01234567"),

		Command:String::from(
			"Maintain Build --Profile debug-bundled -- --no-bundle",
		),

		Host:String::from("win-x64"),

		Package_Root:Temp.Path.display().to_string(),

		App_Root:Temp.Path.join("app").display().to_string(),

		Target_Dir:String::from("Target/debug"),

		Map_Kind:String::from("tauriResources"),

		Map:json!({
			"../Cocoon/Target/Bootstrap/Implementation/Cocoon":"Cocoon/Target/Bootstrap/Implementation/Cocoon"
		}),

		Destinations:vec![String::from(
			"Cocoon/Target/Bootstrap/Implementation/Cocoon",
		)],

		Executable:Some(Executable_Facts {
			Name:String::from("Mountain.exe"),

			Override:false,

			Source:None,
		}),

		Executable_Path:None,

		Node:Tauri_Node_Facts(),

		HTTP_Entrypoint:None,

		HTTP_Entrypoint_Present:false,

		Test:None,

		Notes:vec![String::from("fixture")],
	}
}

fn Fixture(Name:&str) -> (Temp, Package_Source, Package_Manifest) {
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
	Temp:&Temp,

	Name:&str,
) -> (Package_Source, crate::Build::Resolution::Plan::Struct) {
	let Land = Temp.Path.join("land");

	let Binary = format!("Mountain{}", std::env::consts::EXE_SUFFIX);

	Write_File(
		&Land,
		&format!("Target/debug/{Binary}"),
		b"mountain-executable-fixture",
	);

	let Triple =
		crate::Build::Contract::Target::Detect::Fn().expect("target triple");

	let Node = crate::Build::Contract::Target::Node::Executable::Fn(
		&Land, &Triple, "24",
	);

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
			Land_Root:Land.display().to_string(),

			Build_Kind:String::from("product"),

			Source:String::from("Tauri"),

			Variant:String::from("Bundled"),

			Flavor:String::from("Bundled"),

			Profile:String::from("debug-bundled"),

			Target:String::from("debug"),

			Commit:String::from("0123456789abcdef0123456789abcdef01234567"),

			Command:String::from(
				"Maintain Build --Profile debug-bundled -- --no-bundle",
			),

			Host: ::Runtime::Host::Label::Fn(),

			Package_Root:Package_Root.display().to_string(),

			App_Root:Package_Root.join("app").display().to_string(),

			Target_Dir:Land.join("Target/debug").display().to_string(),

			Map_Kind:String::from("tauriResources"),

			Map:json!({
				"../Cocoon/Target/Bootstrap/Implementation/Cocoon":"Cocoon/Target/Bootstrap/Implementation/Cocoon",
				"../Sky/Target/Favicon":"Favicon"
			}),

			Destinations:vec![
				String::from("Cocoon/Target/Bootstrap/Implementation/Cocoon"),
				String::from("Favicon"),
			],

			Executable:Some(Executable_Facts {
				Name:Binary.clone(),

				Override:false,

				Source:None,
			}),

			Executable_Path:Some(
				Land.join("Target/debug").join(&Binary).display().to_string(),
			),

			Node:Node_Facts {
				Name:Node_Name,

				Source:Node.display().to_string(),

				Source_Version_Directory:Node
					.parent()
					.map(|Each| Each.display().to_string())
					.unwrap_or_default(),

				Version:String::from("v24.24.0"),
			},

			HTTP_Entrypoint:None,

			HTTP_Entrypoint_Present:false,

			Test:None,

			Notes:vec![String::from(Name)],
		},
		Plan,
	)
}

/// A minimal Rest package source rooted at `<Temp>/land` with the Rest tree and
/// one node binary.
fn Rest_Stage_Source(
	Temp:&Temp,

	Name:&str,
) -> (Package_Source, crate::Build::Resolution::Plan::Struct) {
	let Land = Temp.Path.join("land");

	let Tree = Land.join("Element/Rest/Target/Microsoft/VSCode");

	Write_File(&Tree, "serve.js", b"serve();\n");

	Write_File(&Tree, "out/main.js", b"main();\n");

	Write_File(&Tree, "extensions/git/package.json", b"{\"name\":\"git\"}\n");

	Write_File(&Tree, "product.json", b"{\"nameShort\":\"Land\"}\n");

	let Triple =
		crate::Build::Contract::Target::Detect::Fn().expect("target triple");

	let Node = crate::Build::Contract::Target::Node::Executable::Fn(
		&Land, &Triple, "24",
	);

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

	let Segments:Vec<&str> = Plan.Staging.split('/').collect();

	let Package_Root = Temp
		.Path
		.join("built")
		.join(::Runtime::Host::Label::Fn())
		.join(&Plan.Staging);

	let Source = Package_Source {
		Land_Root:Land.display().to_string(),

		Build_Kind:String::from("product"),

		Source:String::from("Rest"),

		Variant:Segments[0].to_string(),

		Flavor:Segments[1].to_string(),

		Profile:Plan.Profile.clone(),

		Target:match Plan.Cargo_Profile.as_str() {
			"dev" => String::from("debug"),

			_ => String::from("release"),
		},

		Commit:String::from("0123456789abcdef0123456789abcdef01234567"),

		Command:Plan.Commands.first().cloned().unwrap_or_default(),

		Host: ::Runtime::Host::Label::Fn(),

		Package_Root:Package_Root.display().to_string(),

		App_Root:Package_Root.join("app").display().to_string(),

		Target_Dir:Tree.display().to_string(),

		Map_Kind:String::from("restTree"),

		Map:json!({}),

		Destinations:Vec::new(),

		Executable:None,

		Executable_Path:None,

		Node:Node_Facts {
			Name:Node_Name,

			Source:Node.display().to_string(),

			Source_Version_Directory:Node
				.parent()
				.map(|Each| Each.display().to_string())
				.unwrap_or_default(),

			Version:String::from("v24.24.0"),
		},

		HTTP_Entrypoint:Some(String::from("serve.js")),

		HTTP_Entrypoint_Present:false,

		Test:None,

		Notes:vec![String::from(Name)],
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
			Files:5,

			Directories:7,

			Bytes:(b"mountain-executable-fixture".len()
				+ b"node-executable-fixture".len()
				+ b"console.log('workbench');\n".len()
				+ b"module.exports = 1;\n".len()
				+ "汉语\n".len()) as u64,
		}
	);

	let Manifest_Bytes =
		std::fs::read(Temp.Path.join("BUILD.json")).expect("read BUILD.json");

	assert_ne!(&Manifest_Bytes[..3], &[0xEFu8, 0xBB, 0xBF]);

	let Parsed:Package_Manifest =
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

	let Lines:Vec<&str> = Text.lines().collect();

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

	let mut Sorted:Vec<String> =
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
	let Parsed:Package_Manifest = serde_json::from_str(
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

	let Triple =
		crate::Build::Contract::Target::Detect::Fn().expect("target triple");

	let Node = crate::Build::Contract::Target::Node::Executable::Fn(
		&Land, &Triple, "24",
	);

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
		Requested:true,

		Package_Root:None,

		Built_Root:None,

		Exe_Path:None,
	};

	let Derived =
		Source::Derive(&Land, &Context.Plan, &Context.Environment, &Request)
			.expect("derive package source");

	let Segments:Vec<&str> = Context.Plan.Staging.split('/').collect();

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

fn Package_Cache_Entries(Root:&Path) -> Vec<Hosted::Cache::Entry::Entry> {
	Hosted::Stage::Cache::Manager_Of(Root)
		.Entries()
		.into_iter()
		.filter(|Entry| {
			Cache::Namespaces.iter().any(|Each| *Each == Entry.Namespace.as_str())
		})
		.collect()
}

static CACHE_SERIAL:std::sync::Mutex<()> = std::sync::Mutex::new(());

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

	let Land = std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let Package_Root = PathBuf::from(&Source.Package_Root);

	let (First, _, _) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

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
	let (Again, _, _) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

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

	let (Recovered, _, _) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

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

	std::fs::write(&Entry_Path, b"not-a-json-envelope").expect("corrupt envelope");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert!(Report.Corrupt >= 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Healed, _, _) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Healed.expect("healed").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// Removed package outputs make both markers stale and prunable.
	std::fs::remove_dir_all(Package_Root.join("app")).expect("remove app");

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	let (Rebuilt, _, _) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Rebuilt.expect("rebuilt").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// A second package root plus the bounded cap keeps the newest entries.
	let Package_Root_B = Land.join("built/package-gc-b");

	let Source_B = Package_Source {
		Package_Root:Package_Root_B.display().to_string(),

		App_Root:Package_Root_B.join("app").display().to_string(),

		..Source.clone()
	};

	let (Second, _, _) = Stage::Stage_Source_With_Decisions(&Source_B, &Plan);

	assert!(Second.expect("second package").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 4);

	let Report = Cache::Prune(&Land, None, 2);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);
}

#[test]
fn Package_Cache_Cross_Owner_Invalidation_And_Maintain() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("package-gc-invalidate");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-invalidate");

	let Land = std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, _, _) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert!(!Cache::Cross_Owner_Changed(&[String::from("README.md")]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"./Element/Sky/Public/product.json"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element\\Maintain\\Configuration\\Source\\Build\\Resolution\\Plan.rs"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Build/Package/Stage.rs"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(".config/land/config.json")]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"built/win-x64/Bundled/Bundled/debug-bundled/BUILD.json"
	)]));

	assert!(Cache::Cross_Owner_Changed(&[String::from(
		"Element/Maintain/Configuration/Source/Configuration/Profile.rs"
	)]));

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Other_Key = Hosted::Cache::Key::Key::Of(
		"maintain-wind-compile", "keep-me", "producer", "source",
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
			&[String::from("Element/Sky/Public/product.json")],
		),
		2
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(Manager
		.Entries()
		.iter()
		.any(|Entry| Entry.Namespace == "maintain-wind-compile"));

	let (Again, _, _) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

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

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(Manager
		.Entries()
		.iter()
		.any(|Entry| Entry.Namespace == "maintain-wind-compile"));
}

#[test]
fn Package_Cache_Corrupt_Object_Is_Pruned_And_Healed_On_Stage() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Temp = Temp::New("package-gc-object");

	let (mut Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-object");

	let Land = std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let Package_Root = Land.join("built/package-gc-object");

	Source.Package_Root = Package_Root.display().to_string();

	Source.App_Root = Package_Root.join("app").display().to_string();

	let (First, _, _) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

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

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert!(Report.Corrupt >= 1);

	assert_eq!(Package_Cache_Entries(&Land).len(), 1);

	let (Healed, _, _) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	let Healed = Healed.expect("healed stage");

	assert!(Healed.Verification.Verified, "{:?}", Healed.Verification.Errors);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert_eq!(
		Hosted::Digest::Bytes::Fn(&std::fs::read(&Object).expect("healed object")),
		Digest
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

	let Land = std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, _, _) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Other_Key = Hosted::Cache::Key::Key::Of(
		"maintain-wind-compile", "hook-keep", "producer", "source",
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

	// Pipeline cross-owner product change invalidates only package entries.
	let _ = crate::Build::Pipeline::Invalidate_Verification(
		&Land,
		&[String::from("Element/Sky/Public/product.json")],
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(Other_Present());

	let (Again, _, _) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(Again.expect("again").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	// Watch negative control: unrelated paths leave package entries intact.
	assert_eq!(
		crate::Build::Watch::Invalidate_Changed(&Land, &[String::from("README.md")]),
		0
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	assert!(Other_Present());

	// Watch cross-owner package source change invalidates only package entries.
	let _ = crate::Build::Watch::Invalidate_Changed(
		&Land,
		&[String::from(
			"Element/Maintain/Configuration/Source/Build/Package/Stage.rs",
		)],
	);

	assert_eq!(Package_Cache_Entries(&Land).len(), 0);

	assert!(Other_Present());

	let Real = Root();

	let Watch_Plan = crate::Build::Watch::Map(
		&Real,
		&crate::Build::Watch::Batch::From_Paths(
			&Real,
			&[String::from(
				"Element/Maintain/Configuration/Source/Gate.rs",
			)],
		),
	)
	.expect("watch plan");

	let mut Changed_Plan = Watch_Plan.clone();

	Changed_Plan.Changed =
		vec![String::from("Element/Sky/Public/product.json")];

	assert!(!Changed_Plan.Bypasses_Cache());

	let (Before_Plan, _, _) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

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

	let Land = std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, _, _) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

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

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 0);

	assert_eq!(Report.Invalidated, 2);

	assert_eq!(Cache::Last_Invalidated(), 0);

	assert_eq!(Cache::Last_Prune(), Some(Report.clone()));

	let JSON = Report.To_JSON();

	assert_eq!(JSON["invalidated"], 2);

	assert!(Report.Summary().contains("invalidated=2"));

	Cache::Reset_Prune_State();

	assert!(Cache::Last_Prune().is_none());

	assert_eq!(Cache::Last_Invalidated(), 0);

	// Automatic prune guard: bypass scope disables it; otherwise it matches
	// the shared cache gate.
	{
		let _Bypass = crate::Validate::Incremental::Bypass_Scope::Enter();

		assert!(!Stage::Automatic_Prune_Active());
	}

	assert_eq!(
		Stage::Automatic_Prune_Active(),
		Hosted::Cache::Enabled::Fn()
	);
}

fn Create_Symlink_File(From:&Path, To:&Path) -> bool {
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

fn Create_Symlink_Dir(From:&Path, To:&Path) -> bool {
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
