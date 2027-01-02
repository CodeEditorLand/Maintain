//! # Test::Provenance::Support::Shard::Shard_Certificate: build a shard certificate with the given input and output digest rows.

/// Build a shard certificate with the given input and output digest rows.
pub(crate) fn Fn(
	Inputs: Vec<Hosted::Certificate::DigestRow>,

	Outputs: Vec<Hosted::Certificate::DigestRow>,
) -> Hosted::Derivation::Certificate {
	Hosted::Derivation::Certificate {
		Schema: Hosted::Certificate::Schema.to_string(),

		Machine: Hosted::Derivation::MachineVersion.to_string(),

		Domain: String::from("Maintain.Test"),

		Generator: String::from("Maintain Test"),

		Version: String::from("test/1"),

		Input: Hosted::Derivation::Key(String::new()),

		Key: Hosted::Derivation::Key(String::new()),

		Dependencies: Vec::new(),

		Stages: Vec::new(),

		Inputs,

		Outputs,

		Findings: Vec::new(),

		Invariants: Vec::new(),

		Regen: String::from("Maintain Test"),

		Policy: String::from("CheckedIn"),

		Metadata: Default::default(),
	}
}
