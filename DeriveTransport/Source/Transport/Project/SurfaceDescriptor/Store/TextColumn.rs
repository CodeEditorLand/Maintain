//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Store::TextColumn: build one typed text column for a derived row
//!
//! ## Contract
//!
//! - `Fn(Name, Value) -> Store::Derived::Column::DerivedColumn`: one `Text`
//!   value.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Store`; the
//!   parent module owns the shared contract.

/// Build one typed text column for a derived row.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Name: &str,

	Value: &str,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Store::Derived::Value::DerivedValueEnum::Text(Value.to_string()),
	}
}
