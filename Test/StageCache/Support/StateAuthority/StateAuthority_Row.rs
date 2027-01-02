//! # Test::StageCache::Support::StateAuthority::StateAuthority_Row: Build the StateAuthority row fixture for one key.

/// Build the StateAuthority row fixture for one key.
pub(crate) fn Fn(Key: &str) -> Store::Derived::Row::DerivedRowType {
	Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::StateAuthority,

		Key: Key.to_string(),

		Values: vec![Store::Derived::Column::DerivedColumn {
			Name: String::from("Authority"),

			Value: Store::Derived::Value::DerivedValueEnum::Text(String::from(
				"Fixture",
			)),
		}],

		Provenance: String::from("test"),

		Source_Digest: String::new(),
	}
}
