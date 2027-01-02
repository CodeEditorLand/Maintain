//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Identifier::ShapePrefix: the leading slash segment of a source row id
//!
//! ## Contract
//!
//! - `Fn(ID) -> &str`: the leading `/` segment of a source row id, or
//!   `Transport` when absent.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Identifier`; the
//!   parent module owns the shared contract.

/// The leading `/` segment of a source row id.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(ID: &str) -> &str {
	ID.split('/').next().unwrap_or("Transport")
}
