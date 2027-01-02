//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Store::UnsignedColumn: build one typed unsigned column for a derived row
//!
//! ## Contract
//!
//! - `Fn(Name, Value) -> Store::Derived::Column::DerivedColumn`: one `Unsigned`
//!   value.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Store`; the
//!   parent module owns the shared contract.

/// Build one typed unsigned column for a derived row.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Name: &str,

	Value: u64,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Unsigned(Value),
	}
}
