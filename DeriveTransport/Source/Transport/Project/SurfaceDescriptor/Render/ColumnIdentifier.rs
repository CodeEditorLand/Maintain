//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Render::ColumnIdentifier: the packed-column identifier of one projection column name
//!
//! ## Contract
//!
//! - `Fn(Name) -> String`: the uppercase packed-column identifier of one column
//!   name.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Render`; the
//!   parent module owns the shared contract.

/// The packed-column identifier of one projection column name.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Name: &str,
) -> String {
	Name.to_uppercase()
}
