//! # StateAuthority::Test::Support::Row: build one typed StateAuthority row fixture

pub fn Fn() -> Store::Derived::Row::DerivedRowType {
	Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::StateAuthority,

		Key: String::from("Authority"),

		Values: vec![Store::Derived::Column::DerivedColumn {
			Name: String::from("Authority"),

			Value: Store::Derived::Value::DerivedValueEnum::Text(
				String::from("Fixture"),
			),
		}],

		Provenance: String::from("test@1"),

		Source_Digest: String::new(),
	}
}
