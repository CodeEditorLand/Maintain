//! # Build::Package::Probe: hardened package and manifest-digest probe
//!
//! ## Contract
//!
//! - `Probe_Package(Package_Root, Verify_JSON) -> Probe_Outcome`: compares the
//!   packaged `BUILD.json` SHA-256 with the `buildJson.sha256` reported by
//!   `Maintain Build Package Verify --JSON`, then requires the report to be
//!   verified and the package to pass a fresh `Verify::Verify_Package`.
//! - `Probe_Outcome`: the typed `land.package-probe/1` report with both
//!   digests, match flags and every finding; `Passed` is true only when
//!   `Findings` is empty.
//! - `MUST NOT` write any file; the probe is read-only.
//! - `MUST` fail on a tampered package, a stale or unverified verify report, a
//!   mismatched manifest digest, bad counts/hashes/checksums or a missing
//!   `BUILD.json`.
//!
//! ## Limits
//!
//! - Reads the captured JSON report; the caller runs `Maintain Build Package
//!   Verify --JSON` and passes its bytes.
//! - Does not launch or smoke-test the package.
//!
//! ## Commands
//!
//! - `Target/debug/Maintain.exe Build Package Verify --PackageRoot <package>
//!   --JSON > <verify.json>` writes the captured `land.package-verify/1`
//!   report.
//! - `Target/debug/Maintain.exe Build Package Probe --PackageRoot <package>
//!   --VerifyReport <verify.json>` compares the packaged `BUILD.json` SHA-256
//!   with `buildJson.sha256`, requires `verified: true`, and runs a fresh
//!   `Verify_Package`. Green: exit 0, `passed: true`, `manifestDigestMatched:
//!   true`, `freshVerified: true`, empty `findings`. Red: exit 1 naming every
//!   finding (tampered content, unlisted file, BOM, stale or unverified report,
//!   digest mismatch, missing manifest).

/// The hardened package probe report schema identifier.
pub const Probe_Schema_ID:&str = "land.package-probe/1";

/// The `land.package-probe/1` result of probing one package and its verify
/// report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Probe_Outcome {

	/// The probe report schema identifier.
	#[serde(rename = "schema")]
	pub Schema:String,

	/// The probed package root.
	#[serde(rename = "packageRoot")]
	pub Package_Root:String,

	/// Whether every hardened check passed.
	#[serde(rename = "passed")]
	pub Passed:bool,

	/// The SHA-256 measured from the packaged `BUILD.json` bytes.
	#[serde(rename = "packagedManifestSha256")]
	pub Packaged_Manifest_SHA256:Option<String>,

	/// The `buildJson.sha256` carried by the captured verify report.
	#[serde(rename = "reportedManifestSha256")]
	pub Reported_Manifest_SHA256:Option<String>,

	/// Whether the packaged and reported manifest digests agree.
	#[serde(rename = "manifestDigestMatched")]
	pub Manifest_Digest_Matched:bool,

	/// Whether the captured report says `verified: true`.
	#[serde(rename = "reportVerified")]
	pub Report_Verified:bool,

	/// Whether a fresh `Verify::Verify_Package` says `verified: true`.
	#[serde(rename = "freshVerified")]
	pub Fresh_Verified:bool,

	/// Every failed check, in deterministic check order.
	#[serde(rename = "findings")]
	pub Findings:Vec<String>,
}

/// Compare one package with a captured `Maintain Build Package Verify --JSON`
/// report and require both the report and a fresh verification to pass.
pub fn Probe_Package(Package_Root:&Path, Verify_JSON:&str) -> Probe_Outcome {

	let mut Findings:Vec<String> = Vec::new();

	let Verify_JSON =
		Verify_JSON.strip_prefix('\u{feff}').unwrap_or(Verify_JSON);

	let Manifest_Path = Package_Root.join(Manifest_File);

	let Packaged = match Hosted::Digest::Stream::Read(&Manifest_Path) {
		Ok((Digest, _)) => Some(Digest.to_ascii_uppercase()),

		Err(Why) => {
			Findings.push(format!(
				"packaged {Manifest_File} unreadable at {}: {Why}",

				Manifest_Path.display()
			));

			None
		},
	};

	let Report = match serde_json::from_str::<Verify_Report>(Verify_JSON) {
		Ok(Report) => Some(Report),

		Err(Why) => {
			Findings.push(format!("verify report parse: {Why}"));

			None
		},
	};

	let mut Reported:Option<String> = None;

	let mut Report_Verified = false;

	if let Some(Report) = &Report {
		if Report.Schema != Verify_Schema_ID {
			Findings.push(format!(
				"verify report schema '{}' != '{Verify_Schema_ID}'",

				Report.Schema
			));
		}

		Report_Verified = Report.Verified;

		Reported = Report.Build_JSON.as_ref().map(|Each| Each.SHA256.clone());

		if !Report.Verified {
			Findings.push(String::from("verify report is not verified"));
		}

		for Error in &Report.Errors {
			Findings.push(format!("verify report error: {Error}"));
		}

		if Report.Build_JSON.is_none() {
			Findings.push(String::from(
				"verify report carries no buildJson digest",
			));
		}

		match &Report.Counts {
			Some(Counts) if !Counts.Matched => {
				Findings.push(String::from("verify report counts do not match"))
			},

			Some(_) => {},

			None => {
				Findings
					.push(String::from("verify report carries no counts check"))
			},
		}

		if !Report.Executable.Matched {
			Findings.push(String::from(
				"verify report executable hash check failed",
			));
		}

		if !Report.Node.Matched {
			Findings.push(String::from("verify report node hash check failed"));
		}

		if !Report.Sums.Exists {
			Findings.push(String::from("verify report checksum file missing"));
		}

		if Report.Sums.Bad > 0 {
			Findings.push(format!(
				"verify report checksum mismatches: {}",

				Report.Sums.Bad
			));
		}

		if Report.Sums.Missing > 0 {
			Findings.push(format!(
				"verify report missing checksum entries: {}",

				Report.Sums.Missing
			));
		}

		if Report.Sums.Unreadable > 0 {
			Findings.push(format!(
				"verify report unreadable checksum entries: {}",

				Report.Sums.Unreadable
			));
		}

		if Report.Sums.Malformed > 0 {
			Findings.push(format!(
				"verify report malformed checksum lines: {}",

				Report.Sums.Malformed
			));
		}

		if Report.Sums.Duplicate > 0 {
			Findings.push(format!(
				"verify report duplicate checksum entries: {}",

				Report.Sums.Duplicate
			));
		}

		if Report.Sums.Unlisted > 0 {
			Findings.push(format!(
				"verify report unlisted package files: {}",

				Report.Sums.Unlisted
			));
		}

		if Report.Sums.Extra > 0 {
			Findings.push(format!(
				"verify report extra checksum entries: {}",

				Report.Sums.Extra
			));
		}

		if !Report.Sums.UTF_No_BOM {
			Findings
				.push(String::from("verify report checksum file has a BOM"));
		}
	}

	let Manifest_Digest_Matched = match (&Packaged, &Reported) {
		(Some(Packaged), Some(Reported)) => {
			Packaged.eq_ignore_ascii_case(Reported)
		},

		_ => false,
	};

	if !Manifest_Digest_Matched {
		Findings.push(format!(
			"manifest digest mismatch: packaged {Packaged:?}, verify report \
			 {Reported:?}"
		));
	}

	let Fresh = Verify::Verify_Package(Package_Root);

	let Fresh_Verified = Fresh.Verified;

	if !Fresh_Verified {
		for Error in &Fresh.Errors {
			Findings.push(format!("fresh verify error: {Error}"));
		}
	}

	let Passed = Findings.is_empty();

	Probe_Outcome {
		Schema:Probe_Schema_ID.to_string(),

		Package_Root:Package_Root.display().to_string(),

		Passed,

		Packaged_Manifest_SHA256:Packaged,

		Reported_Manifest_SHA256:Reported,

		Manifest_Digest_Matched,

		Report_Verified,

		Fresh_Verified,

		Findings,
	}
}

use std::path::Path;

use serde::{
	Deserialize,
	Serialize,
};

use super::{
	Schema::{
		Manifest_File,
		Verify_Report,
		Verify_Schema_ID,
	},
	Verify,
};

#[cfg(test)]
mod Tests;
