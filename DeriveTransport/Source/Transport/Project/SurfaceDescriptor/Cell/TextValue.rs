//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Cell::TextValue: read one text column of a derived row
//!
//! ## Contract
//!
//! - `Fn(Row, Name) -> String`: the text value of the named column, or the
//!   empty string when absent or not text.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Cell`; the parent
//!   module owns the shared contract.

/// Read one text column of a derived row, or the empty string.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> String {
	match Row.Values.iter().find(|Each| Each.Name == Name) {
		Some(Column) => {
			match &Column.Value {
				Store::Derived::Value::DerivedValueEnum::Text(Text) => {
					Text.clone()
				},

				_ => String::new(),
			}
		},

		None => String::new(),
	}
}
