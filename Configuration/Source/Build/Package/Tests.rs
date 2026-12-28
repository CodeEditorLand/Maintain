//! # Build::Package::Tests: unit fixtures for the packaging manifest emitter

use std::{
	path::{Path, PathBuf},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::json;

use super::{
	Checksum,
	Emit,
	Ledger,
	Schema::{
		Counts,
		Executable_Facts,
		Node_Facts,
		Package_Facts,
		Package_Manifest,
		Schema_ID,
	},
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
		let Full = self.Path.join(Relative);

		if let Some(Parent) = Full.parent() {
			std::fs::create_dir_all(Parent).expect("create fixture parent");
		}

		std::fs::write(&Full, Bytes).expect("write fixture");
	}
}

impl Drop for Temp {

	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Path); }
}

fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

fn Facts(Temp:&Temp) -> Package_Facts {

	Package_Facts {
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

		Node:Node_Facts {
			Name:String::from("node.exe"),

			Source:String::from(
				"Element/SideCar/x86_64-pc-windows-msvc/NODE/24/node.exe",
			),

			Source_Version_Directory:String::from(
				"Element/SideCar/x86_64-pc-windows-msvc/NODE/24",
			),

			Version:String::from("v24.24.0"),
		},

		HTTP_Entrypoint:None,

		HTTP_Entrypoint_Present:false,

		Test:None,

		Notes:vec![String::from("fixture")],
	}
}

fn Fixture(Name:&str) -> (Temp, Package_Facts, Package_Manifest) {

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

	let Json = r#"{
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
	}"#;

	let Parsed:Package_Manifest =
		serde_json::from_str(Json).expect("parse legacy manifest");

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
