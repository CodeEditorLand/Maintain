//! # StateAuthority::Derived::Column: one typed column for a derived StateAuthority row

/// One typed column for a derived StateAuthority row.
pub(crate) fn Fn(
	Name: &str,

	Value: Store::Derived::Value::DerivedValueEnum,
) -> Store::Derived::Column::DerivedColumn {
	Store::Derived::Column::DerivedColumn { Name: Name.to_string(), Value }
}
