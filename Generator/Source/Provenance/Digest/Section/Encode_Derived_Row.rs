//! # Provenance::Digest::Section::Encode_Derived_Row: deterministic text encoding of one derived row

/// Deterministic text encoding of one derived row for a stable section digest.
pub(in crate::Provenance::Digest) fn Fn(Row: &Store::Derived::Row::DerivedRowType) -> String {
	let mut Out = format!(
		"{}\t{}\t{}\t{}",
		Row.Kind.Name(),
		Row.Key,
		Row.Provenance,
		Row.Source_Digest
	);

	for Column in &Row.Values {
		Out.push('\t');

		Out.push_str(&Column.Name);

		Out.push('=');

		match &Column.Value {
			Store::Derived::Value::DerivedValueEnum::Text(Text) => {
				Out.push_str(Text)
			},

			Store::Derived::Value::DerivedValueEnum::Flag(Flag) => {
				Out.push_str(if *Flag { "true" } else { "false" })
			},

			Store::Derived::Value::DerivedValueEnum::Unsigned(Number) => {
				Out.push_str(&Number.to_string())
			},

			Store::Derived::Value::DerivedValueEnum::TextList(Items) => {
				Out.push_str(&Items.join("\u{1f}"))
			},
		}
	}

	Out
}
