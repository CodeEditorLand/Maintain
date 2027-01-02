//! # Provenance::Check::Test::Certificate: build one test certificate with one input digest row

/// Build one `Land.Certificate/1` certificate over `Input.txt` with the given
/// version.
pub(super) fn Fn(
	Root: &Path,

	Version: &str,
) -> Hosted::Derivation::Certificate {
	Hosted::Derivation::Certificate {
		Schema: Hosted::Certificate::Schema.to_string(),

		Machine: Hosted::Derivation::MachineVersion.to_string(),

		Domain: String::from("Maintain.Test"),

		Generator: String::from("Maintain Test"),

		Version: Version.to_string(),

		Input: Hosted::Derivation::Key(String::new()),

		Key: Hosted::Derivation::Key(String::new()),

		Dependencies: Vec::new(),

		Stages: Vec::new(),

		Inputs: vec![
			Hosted::Certificate::DigestRow::From_File(Root, "Input.txt")
				.expect("input row"),
		],

		Outputs: Vec::new(),

		Findings: Vec::new(),

		Invariants: Vec::new(),

		Regen: String::from("Maintain Test"),

		Policy: String::from("CheckedIn"),

		Metadata: Default::default(),
	}
}

use std::path::Path;
