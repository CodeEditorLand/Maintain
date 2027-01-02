//! # Provenance::Check::Test::Ledger: build one test generation-ledger view with one generator row

/// Build one test generation-ledger view with one `Maintain.Test` generator
/// row.
pub(super) fn Fn() -> crate::Registry::Ledger::RegistryLedgerRow {
	crate::Registry::Ledger::RegistryLedgerRow {
		Schema: String::from("Land.Generation/1"),

		Owners: Vec::new(),

		Generators: vec![crate::Registry::Ledger::Row::LedgerRowRow {
			ID: String::from("Maintain.Test"),

			Owner: String::from("Maintain"),

			Producer: String::from("Maintain Test"),

			Source: String::from("Source.rs"),

			Version: String::from("test/1"),

			Schema: String::from("Test/1"),

			Certificate: String::from("Cert.json"),

			Regen: String::from("Maintain Test"),

			Policy: String::from("CheckedIn"),

			CertificatePolicy: String::from("Canonical"),

			Status: String::from("Registered"),

			Model: String::from("Model"),

			Inputs: vec![String::from("Input.txt")],

			Outputs: vec![String::from("Output.txt")],

			Renderer: String::from("Raw"),

			Effect: String::from("Write"),

			Gate: String::from("TestGate"),

			..Default::default()
		}],

		Artifacts: Vec::new(),

		Findings: Vec::new(),

		Overlaps: Vec::new(),

		EmissionExemptions: Vec::new(),

		EmissionBaseline: Vec::new(),
	}
}
