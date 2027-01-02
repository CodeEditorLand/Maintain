//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Cell::Text: whether a derived row has a non-empty text column
//!
//! ## Contract
//!
//! - `Fn(Row, Name) -> bool`: true when `TextValue::Fn(Row, Name)` is
//!   non-empty.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Cell`; the parent
//!   module owns the shared contract.

/// Whether a derived row has a non-empty text column.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Row: &Store::Derived::Row::DerivedRowType,
	Name: &str,
) -> bool {
	!TextValue::Fn(Row, Name).is_empty()
}

use super::TextValue;
