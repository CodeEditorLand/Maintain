//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Field::Column: build one typed derived-store column
//!
//! ## Contract
//!
//! - `Fn(Name:&str, Value:Store::Derived::Value::DerivedValueEnum) ->
//!   Store::Derived::Column::DerivedColumn`: build one typed column with the
//!   given name and value.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Field`; the parent
//!   module owns the shared contract.

/// Build one typed derived-store column.
pub fn Fn(
	Name: &str,

	Value: Store::Derived::Value::DerivedValueEnum,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn { Name: Name.to_string(), Value }
}
