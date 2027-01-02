//! # Test::Provenance::Support::Shard::Constant_Row: build one upstream constant table row.

/// Build one upstream constant table row.
pub(crate) fn Fn(Name: &str) -> Store::Upstream::Constant::Type {
	Store::Upstream::Constant::Type {
		Name: Name.to_string(),

		Value: String::from("value"),

		Family: String::from("family"),

		Origin: String::from("origin:1"),
	}
}
