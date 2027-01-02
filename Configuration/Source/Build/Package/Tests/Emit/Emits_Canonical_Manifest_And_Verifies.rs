//! # Build::Package::Tests::Emit::Emits_Canonical_Manifest_And_Verifies: emit writes the canonical manifest and sums and Verify accepts the package

/// Emit writes the canonical manifest and sums and Verify accepts the package.
#[test]
fn Emits_Canonical_Manifest_And_Verifies() {
	let (Temp, _Facts, Manifest) = Fixture("emit");

	let Outcome = Emit::Write_Manifest::Fn(&Manifest).expect("write manifest");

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

use crate::Build::Package::{Checksum, Emit, Ledger, Schema::{Counts, Package_Manifest, Schema_ID}, Verify};
use crate::Build::Package::Tests::Support::Source::Fixture::Fn as Fixture;
