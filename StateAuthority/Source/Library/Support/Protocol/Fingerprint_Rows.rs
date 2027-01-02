//! # StateAuthority::Support::Protocol::Fingerprint_Rows: append MainThreadProtocol rows to a derivation fingerprint

/// Append the typed MainThreadProtocol rows to a derivation fingerprint.
pub(crate) fn Fn(
	Fingerprint: &mut Hosted::Derivation::Fingerprint,

	Rows: &[Store::Derived::Row::DerivedRowType],
) {
	Fingerprint.Text(&MainThreadProtocolRows());

	Fingerprint.Usize(Rows.len());

	for Row in Rows {
		Fingerprint.Text(&Row.Key);

		Fingerprint.Text(&Row.Provenance);

		Fingerprint.Text(&Row.Source_Digest);

		for Column in &Row.Values {
			Fingerprint.Text(&Column.Name);

			match &Column.Value {
				Store::Derived::Value::DerivedValueEnum::Text(Value) => {
					Fingerprint.Text("Text");

					Fingerprint.Text(Value);
				},

				Store::Derived::Value::DerivedValueEnum::Flag(Value) => {
					Fingerprint.Text("Flag");

					Fingerprint.Bool(*Value);
				},

				Store::Derived::Value::DerivedValueEnum::Unsigned(Value) => {
					Fingerprint.Text("Unsigned");

					Fingerprint.U64(*Value);
				},

				Store::Derived::Value::DerivedValueEnum::TextList(Values) => {
					Fingerprint.Text("TextList");

					Fingerprint.Usize(Values.len());

					for Value in Values {
						Fingerprint.Text(Value);
					}
				},
			}
		}
	}
}

use crate::Constant::Source::MainThreadProtocolRows::Value as MainThreadProtocolRows;
use crate::Derived::Column::Fn as Column;
