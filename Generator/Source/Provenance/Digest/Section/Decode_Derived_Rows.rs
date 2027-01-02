//! # Provenance::Digest::Section::Decode_Derived_Rows: decode canonical derived-row text back into typed rows

/// Decode canonical `Section::Encode_Derived_Row::Fn` lines back into typed rows for one
/// kind; requires the decoded rows to re-encode to exactly `Bytes`.
pub(in crate::Provenance::Digest) fn Fn(
	Kind: Store::Derived::Kind::DerivedKindEnum,

	Bytes: &[u8],
) -> Option<Vec<Store::Derived::Row::DerivedRowType>> {
	if Bytes.is_empty() {
		return Some(Vec::new());
	}

	let Text = std::str::from_utf8(Bytes).ok()?;

	let Body = Text.strip_suffix('\n')?;

	let Schema = Store::Derived::Schema::For::Fn(Kind);

	let mut Rows: Vec<Store::Derived::Row::DerivedRowType> = Vec::new();

	for Line in Body.split('\n') {
		let Fields: Vec<&str> = Line.split('\t').collect();

		if Fields.len() < 4 || Fields[0] != Kind.Name() {
			return None;
		}

		let mut Values: Vec<Store::Derived::Column::DerivedColumn> = Vec::new();

		for Field in &Fields[4..] {
			let (Name, Raw) = Field.split_once('=')?;

			let Declared = Schema.Find(Name)?;

			if Declared.Shapes.len() != 1 {
				return None;
			}

			let Value = match Declared.Shapes[0] {
				Store::Derived::Schema::Shape::SchemaShapeEnum::Text => {
					Store::Derived::Value::DerivedValueEnum::Text(
						Raw.to_string(),
					)
				},

				Store::Derived::Schema::Shape::SchemaShapeEnum::Flag => {
					Store::Derived::Value::DerivedValueEnum::Flag(match Raw {
						"true" => true,

						"false" => false,

						_ => return None,
					})
				},

				Store::Derived::Schema::Shape::SchemaShapeEnum::Unsigned => {
					Store::Derived::Value::DerivedValueEnum::Unsigned(
						Raw.parse().ok()?,
					)
				},

				Store::Derived::Schema::Shape::SchemaShapeEnum::TextList => {
					Store::Derived::Value::DerivedValueEnum::TextList(match Raw
						.is_empty()
					{
						true => Vec::new(),

						false => {
							Raw.split('\u{1f}').map(String::from).collect()
						},
					})
				},
			};

			Values.push(Store::Derived::Column::DerivedColumn {
				Name: Name.to_string(),

				Value,
			});
		}

		let Row = Store::Derived::Row::DerivedRowType {
			Kind,

			Key: Fields[1].to_string(),

			Values,

			Provenance: Fields[2].to_string(),

			Source_Digest: Fields[3].to_string(),
		};

		Row.Validate().ok()?;

		Schema.Validate(&Row).ok()?;

		Rows.push(Row);
	}

	let mut Encoded = String::new();

	for Row in &Rows {
		Encoded.push_str(&Encode_Derived_Row(Row));

		Encoded.push('\n');
	}

	(Encoded.as_bytes() == Bytes).then_some(Rows)
}

use crate::Provenance::Digest::Section::Encode_Derived_Row::Fn as Encode_Derived_Row;
