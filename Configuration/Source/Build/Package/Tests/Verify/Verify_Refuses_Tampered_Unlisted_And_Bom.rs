//! # Build::Package::Tests::Verify::Verify_Refuses_Tampered_Unlisted_And_Bom: Verify refuses tampered, unlisted and BOM-prefixed package files

/// Verify refuses tampered, unlisted and BOM-prefixed package files.
#[test]
fn Verify_Refuses_Tampered_Unlisted_And_Bom() {
	let (Temp, _Facts, Manifest) = Fixture("tamper");

	Emit::Write_Manifest::Fn(&Manifest).expect("write manifest");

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

use crate::Build::Package::{Emit, Verify};
use crate::Build::Package::Tests::Support::Source::Fixture::Fn as Fixture;
