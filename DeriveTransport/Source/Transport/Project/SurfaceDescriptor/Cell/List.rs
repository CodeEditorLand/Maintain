//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Cell::List: read one text-list column of a derived row
//!
//! ## Contract
//!
//! - `Fn(Row, Name) -> Vec<String>`: the text-list value of the named column,
//!   or an empty list when absent or not a text list.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Cell`; the parent
//!   module owns the shared contract.

/// Read one text-list column of a derived row.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Vec<String> {
	match Row.Values.iter().find(|Each| Each.Name == Name) {
		Some(Column) => {
			match &Column.Value {
				Store::Derived::Value::DerivedValueEnum::TextList(Items) => {
					Items.clone()
				},

				_ => Vec::new(),
			}
		},

		None => Vec::new(),
	}
}
