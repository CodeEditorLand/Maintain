//! # Test::StageCache::Support::Implementation::Implementation_Row: Build the Implementation derived row fixture.

/// Build the Implementation derived row fixture.
pub(crate) fn Fn() -> Store::Derived::Row::DerivedRowType {
	Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::ImplementationState,

		Key: String::from("Meta/Schema"),

		Values: vec![Store::Derived::Column::DerivedColumn {
			Name: String::from("Section"),

			Value: Store::Derived::Value::DerivedValueEnum::Text(String::from(
				"Meta",
			)),
		}],

		Provenance: String::from(
			"Maintain.Derive.Implementation@Land.ImplementationState/1",
		),

		Source_Digest: String::new(),
	}
}
