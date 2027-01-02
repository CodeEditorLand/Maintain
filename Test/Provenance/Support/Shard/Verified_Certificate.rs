//! # Test::Provenance::Support::Shard::Verified_Certificate: build a verified certificate with folded input and machine keys.

/// Build a verified certificate with folded input and machine keys.
pub(crate) fn Fn(
	Inputs: Vec<Hosted::Certificate::DigestRow>,
) -> Hosted::Derivation::Certificate {
	let Input_Key =
		Hosted::Derivation::Key::Of(&[b"certificate-test".as_slice()]);

	let Key = Hosted::Derivation::Machine::Fold_Key(&Input_Key, &[]);

	Hosted::Derivation::Certificate {
		Schema: Hosted::Certificate::Schema.to_string(),

		Machine: Hosted::Derivation::MachineVersion.to_string(),

		Domain: String::from("Maintain.Test"),

		Generator: String::from("Maintain Test"),

		Version: String::from("test/1"),

		Input: Input_Key,

		Key,

		Dependencies: Vec::new(),

		Stages: Vec::new(),

		Inputs,

		Outputs: Vec::new(),

		Findings: Vec::new(),

		Invariants: Vec::new(),

		Regen: String::from("Maintain Test"),

		Policy: String::from("CheckedIn"),

		Metadata: Default::default(),
	}
}
