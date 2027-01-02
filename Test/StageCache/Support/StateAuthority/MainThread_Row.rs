//! # Test::StageCache::Support::StateAuthority::MainThread_Row: Build the MainThread derived row fixture.

/// Build the MainThread derived row fixture.
pub(crate) fn Fn() -> Store::Derived::Row::DerivedRowType {
	Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol,

		Key: String::from("Fixture/Method"),

		Values: vec![
			Store::Derived::Column::DerivedColumn {
				Name: String::from("Owner"),

				Value: Store::Derived::Value::DerivedValueEnum::Text(
					String::from("StockRenderer"),
				),
			},
			Store::Derived::Column::DerivedColumn {
				Name: String::from("Method"),

				Value: Store::Derived::Value::DerivedValueEnum::Text(
					String::from("$fixture"),
				),
			},
		],

		Provenance: String::from("test"),

		Source_Digest: String::new(),
	}
}
