//! # Provenance::Digest::Test::DecodeRefusesAmbiguousMultiShapeColumnsAndNonCanonicalText: decode refuses ambiguous multi-shape columns and non-canonical text

#[test]
fn Fn() {
	// FeatureGraph declares Reactor with both Text and Flag shapes; its
	// canonical text is ambiguous and must be refused rather than guessed.
	let Row = Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::FeatureGraph,

		Key: String::from("Node"),

		Values: vec![Store::Derived::Column::DerivedColumn {
			Name: String::from("Reactor"),

			Value: Store::Derived::Value::DerivedValueEnum::Text(
				String::from("true"),
			),
		}],

		Provenance: String::from("test@1"),

		Source_Digest: String::new(),
	};

	let Text = format!("{}\n", Encode_Derived_Row(&Row));

	assert!(
		Decode_Derived_Rows(
			Store::Derived::Kind::DerivedKindEnum::FeatureGraph,
			Text.as_bytes(),
		)
		.is_none()
	);

	// A value containing a tab splits into an undeclared column and fails
	// the exact re-encode round-trip.
	let Tabbed = Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::StateAuthority,

		Key: String::from("Authority"),

		Values: vec![Store::Derived::Column::DerivedColumn {
			Name: String::from("Authority"),

			Value: Store::Derived::Value::DerivedValueEnum::Text(
				String::from("alpha\tNotAColumn=1"),
			),
		}],

		Provenance: String::from("test@1"),

		Source_Digest: String::new(),
	};

	let Text = format!("{}\n", Encode_Derived_Row(&Tabbed));

	assert!(
		Decode_Derived_Rows(
			Store::Derived::Kind::DerivedKindEnum::StateAuthority,
			Text.as_bytes(),
		)
		.is_none()
	);

	// Non-canonical text (wrong kind label, missing trailing newline) is
	// refused too.
	assert!(
		Decode_Derived_Rows(
			Store::Derived::Kind::DerivedKindEnum::StateAuthority,
			b"Other\tAuthority\ttest@1\t\tAuthority=x\n",
		)
		.is_none()
	);

	assert!(
		Decode_Derived_Rows(
			Store::Derived::Kind::DerivedKindEnum::StateAuthority,
			b"StateAuthority\tAuthority\ttest@1\t\tAuthority=x",
		)
		.is_none()
	);
}

use crate::Provenance::Digest::Section::{Decode_Derived_Rows::Fn as Decode_Derived_Rows, Encode_Derived_Row::Fn as Encode_Derived_Row};
