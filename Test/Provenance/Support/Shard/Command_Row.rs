//! # Test::Provenance::Support::Shard::Command_Row: build one command table row at a line.

/// Build one command table row at a line.
pub(crate) fn Fn(ID: &str, Line: u32) -> Store::Contract::Command::Type {
	Store::Contract::Command::Type {
		ID: ID.to_string(),

		Module: String::from("vs/test.ts"),

		Line: Some(Line),

		SourceSHA256: None,

		Side: String::from("browser"),

		Derivation: String::from("test"),
	}
}
