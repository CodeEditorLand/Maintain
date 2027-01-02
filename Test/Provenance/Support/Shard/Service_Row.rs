//! # Test::Provenance::Support::Shard::Service_Row: build one contract service table row.

/// Build one contract service table row.
pub(crate) fn Fn(ID: &str) -> Store::Contract::Service::Type {
	Store::Contract::Service::Type {
		Dependents: 0,

		Derivation: String::from("test"),

		ID: ID.to_string(),

		Line: Some(1),

		Module: String::from("vs/test.ts"),

		Resolution: Store::Contract::Service::Resolution {
			Evidence: String::from("createDecorator('testService')"),

			Key: String::from("ID"),

			Mechanism: String::from("createDecorator"),

			Module: String::from("vs/test.ts"),
		},

		Side: String::from("browser"),

		SourceSHA256: None,

		Symbol: String::from("ITestService"),

		Type: String::new(),
	}
}
