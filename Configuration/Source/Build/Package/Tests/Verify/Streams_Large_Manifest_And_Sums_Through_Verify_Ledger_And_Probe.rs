//! # Build::Package::Tests::Verify::Streams_Large_Manifest_And_Sums_Through_Verify_Ledger_And_Probe: large padded manifest and sums stream through Verify, Ledger and Probe

/// Large padded manifest and checksum files stream through Verify, Ledger and
/// Probe with the same stamps, identity and verification result.
#[test]
fn Streams_Large_Manifest_And_Sums_Through_Verify_Ledger_And_Probe() {
	let (Temp, _Facts, Manifest) = Fixture("large-stream");

	Emit::Write_Manifest::Fn(&Manifest).expect("write manifest");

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

	Emit::Write_Manifest::Fn(&Sums_Manifest).expect("write sums manifest");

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

use crate::Build::Package::{Checksum, Emit, Ledger, Verify};
use crate::Build::Package::Tests::Support::Source::Fixture::Fn as Fixture;
