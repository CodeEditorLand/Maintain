//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Cell::Flag: read one flag column of a derived row
//!
//! ## Contract
//!
//! - `Fn(Row, Name) -> bool`: the flag value of the named column, or false when
//!   absent or not a flag.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Cell`; the parent
//!   module owns the shared contract.

/// Read one flag column of a derived row.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Row: &Store::Derived::Row::DerivedRowType,
	Name: &str,
) -> bool {
	match Row.Values.iter().find(|Each| Each.Name == Name) {
		Some(Column) => {
			match &Column.Value {
				Store::Derived::Value::DerivedValueEnum::Flag(Flag) => *Flag,

				_ => false,
			}
		},

		None => false,
	}
}
