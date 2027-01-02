//! # Build::Package::Probe::Tests: negative-control packages for the hardened probe

use std::{
	path::{Path, PathBuf},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::json;

use super::Probe_Package;
use crate::Build::Package::{
	Checksum,
	Emit,
	Schema::{Executable_Facts, Node_Facts, Package_Manifest, Package_Source},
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
			"land-package-probe-{Name}-{}-{Unique}",
			std::process::id()
		));

		std::fs::create_dir_all(&Path).expect("create temp root");

		Self { Path }
	}

	fn Write(&self, Relative: &str, Bytes: &[u8]) {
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

		Node: Node_Facts {
			Name: String::from("node.exe"),

			Source: String::from(
				"Element/SideCar/x86_64-pc-windows-msvc/NODE/24/node.exe",
			),

			Source_Version_Directory: String::from(
				"Element/SideCar/x86_64-pc-windows-msvc/NODE/24",
			),

			Version: String::from("v24.24.0"),
		},

		HTTP_Entrypoint: None,

		HTTP_Entrypoint_Present: false,

		Test: None,

		Notes: vec![String::from("fixture")],
	}
}

fn Fixture(Name: &str) -> (Temp, Package_Manifest) {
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
		crate::Build::Resolution::Plan::Fn::Fn(&Root(), "debug-bundled", &[])
			.expect("debug-bundled plan");

	let Manifest =
		Emit::Build_Manifest::Fn(&Input_Facts, &Plan, "2026-12-28T18:00:00+02:00")
			.expect("build manifest");

	Emit::Write_Manifest::Fn(&Manifest).expect("write manifest");

	(Temp, Manifest)
}

fn Report_JSON(Package_Root: &Path) -> String {
	let Report = Verify::Verify_Package(Package_Root);

	serde_json::to_string_pretty(&Report).expect("render verify report")
}

#[test]
fn Probe_Accepts_Valid_Package_And_Matches_Manifest_Digest() {
	let (Temp, _Manifest) = Fixture("valid");

	let Report = Verify::Verify_Package(&Temp.Path);

	assert!(Report.Verified, "errors: {:?}", Report.Errors);

	let JSON = Report_JSON(&Temp.Path);

	let Outcome = Probe_Package(&Temp.Path, &JSON);

	assert!(Outcome.Passed, "findings: {:?}", Outcome.Findings);

	assert!(Outcome.Manifest_Digest_Matched);

	assert!(Outcome.Report_Verified);

	assert!(Outcome.Fresh_Verified);

	let Packaged = Checksum::Hash_File(&Temp.Path.join("BUILD.json"))
		.expect("hash manifest");

	assert_eq!(
		Outcome.Packaged_Manifest_SHA256.as_deref(),
		Some(Packaged.as_str())
	);

	assert_eq!(
		Outcome.Reported_Manifest_SHA256.as_deref(),
		Some(Packaged.as_str())
	);
}

#[test]
fn Probe_Rejects_Tampered_Package_Content() {
	let (Temp, _Manifest) = Fixture("tampered-content");

	let JSON = Report_JSON(&Temp.Path);

	Temp.Write("app/out/vs/workbench/workbench.js", b"tampered workbench\n");

	let Outcome = Probe_Package(&Temp.Path, &JSON);

	assert!(!Outcome.Passed);

	assert!(!Outcome.Fresh_Verified);

	assert!(Outcome.Findings.iter().any(|Each| {
		Each.contains("hash mismatch") || Each.contains("fresh verify error")
	}));
}

#[test]
fn Probe_Rejects_Report_Manifest_Digest_Mismatch() {
	let (Temp, _Manifest) = Fixture("digest-mismatch");

	let mut Report = Verify::Verify_Package(&Temp.Path);

	assert!(Report.Verified);

	Report.Build_JSON.as_mut().expect("buildJson stamp").SHA256 =
		"0".repeat(64);

	let JSON =
		serde_json::to_string_pretty(&Report).expect("render tampered report");

	let Outcome = Probe_Package(&Temp.Path, &JSON);

	assert!(!Outcome.Passed);

	assert!(!Outcome.Manifest_Digest_Matched);

	assert!(
		Outcome
			.Findings
			.iter()
			.any(|Each| Each.contains("manifest digest mismatch"))
	);
}

#[test]
fn Probe_Rejects_Unverified_Report() {
	let (Temp, _Manifest) = Fixture("unverified-report");

	let mut Report = Verify::Verify_Package(&Temp.Path);

	Report.Verified = false;

	Report.Errors.push(String::from("fixture refusal"));

	let JSON = serde_json::to_string_pretty(&Report)
		.expect("render unverified report");

	let Outcome = Probe_Package(&Temp.Path, &JSON);

	assert!(!Outcome.Passed);

	assert!(!Outcome.Report_Verified);

	assert!(Outcome.Findings.iter().any(|Each| Each.contains("not verified")));

	assert!(
		Outcome.Findings.iter().any(|Each| Each.contains("fixture refusal"))
	);
}

#[test]
fn Probe_Rejects_Manifest_Changed_After_Report() {
	let (Temp, _Manifest) = Fixture("stale-report");

	let JSON = Report_JSON(&Temp.Path);

	let Manifest_Path = Temp.Path.join("BUILD.json");

	let mut Bytes = std::fs::read(&Manifest_Path).expect("read BUILD.json");

	Bytes.extend_from_slice(b"\n");

	std::fs::write(&Manifest_Path, Bytes).expect("rewrite BUILD.json");

	let Outcome = Probe_Package(&Temp.Path, &JSON);

	assert!(!Outcome.Passed);

	assert!(!Outcome.Manifest_Digest_Matched);

	assert!(
		Outcome
			.Findings
			.iter()
			.any(|Each| Each.contains("manifest digest mismatch"))
	);
}

#[test]
fn Probe_Rejects_Missing_Build_JSON() {
	let (Temp, _Manifest) = Fixture("missing-manifest");

	let JSON = Report_JSON(&Temp.Path);

	std::fs::remove_file(Temp.Path.join("BUILD.json"))
		.expect("remove BUILD.json");

	let Outcome = Probe_Package(&Temp.Path, &JSON);

	assert!(!Outcome.Passed);

	assert!(Outcome.Packaged_Manifest_SHA256.is_none());

	assert!(
		Outcome
			.Findings
			.iter()
			.any(|Each| Each.contains("packaged BUILD.json unreadable"))
	);
}

#[test]
fn Probe_Rejects_Unlisted_Package_File() {
	let (Temp, _Manifest) = Fixture("unlisted-file");

	Temp.Write("app/unlisted.txt", b"extra");

	let JSON = Report_JSON(&Temp.Path);

	let Outcome = Probe_Package(&Temp.Path, &JSON);

	assert!(!Outcome.Passed);

	assert!(!Outcome.Fresh_Verified);

	assert!(Outcome.Findings.iter().any(|Each| Each.contains("not listed")));
}

#[test]
fn Probe_Rejects_Checksum_File_With_BOM() {
	let (Temp, _Manifest) = Fixture("checksum-bom");

	let Sums_Path = Temp.Path.join("SHA256SUMS.txt");

	let Text = std::fs::read_to_string(&Sums_Path).expect("read checksum text");

	let mut Bytes = vec![0xEFu8, 0xBB, 0xBF];

	Bytes.extend_from_slice(Text.as_bytes());

	std::fs::write(&Sums_Path, Bytes).expect("write BOM checksum");

	let JSON = Report_JSON(&Temp.Path);

	let Outcome = Probe_Package(&Temp.Path, &JSON);

	assert!(!Outcome.Passed);

	assert!(!Outcome.Fresh_Verified);

	assert!(Outcome.Findings.iter().any(|Each| Each.contains("BOM")));
}
