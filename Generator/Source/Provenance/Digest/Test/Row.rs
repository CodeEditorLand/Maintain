//! # Provenance::Digest::Test::Row: one StateAuthority derived row fixture

pub(super) fn Fn(
	Key: &str,

	Authority: &str,

	Channels: Vec<&str>,

	Deleted: u64,
) -> Store::Derived::Row::DerivedRowType {
	Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::StateAuthority,

		Key: Key.to_string(),

		Values: vec![
			Store::Derived::Column::DerivedColumn {
				Name: String::from("Authority"),

				Value: Store::Derived::Value::DerivedValueEnum::Text(
					Authority.to_string(),
				),
			},
			Store::Derived::Column::DerivedColumn {
				Name: String::from("Channels"),

				Value: Store::Derived::Value::DerivedValueEnum::TextList(
					Channels.into_iter().map(String::from).collect(),
				),
			},
			Store::Derived::Column::DerivedColumn {
				Name: String::from("Deleted"),

				Value: Store::Derived::Value::DerivedValueEnum::Unsigned(
					Deleted,
				),
			},
		],

		Provenance: String::from("test@1"),

		Source_Digest: String::new(),
	}
}
