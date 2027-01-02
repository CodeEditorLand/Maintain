//! # StateAuthority::Support::Protocol::Text: read one text column from a derived row

pub(crate) fn Fn(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Option<String> {
	Row.Values.iter().find(|Each| Each.Name == Name).and_then(|Each| {
		match &Each.Value {
			Store::Derived::Value::DerivedValueEnum::Text(Value) => {
				Some(Value.clone())
			},

			_ => None,
		}
	})
}
