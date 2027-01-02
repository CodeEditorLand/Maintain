//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Identifier::SplitID: split a source row id at its last slash into shape and member
//!
//! ## Contract
//!
//! - `Fn(ID) -> (String, String)`: `(head, tail)` at the last `/`, or `("Root",
//!   ID)` when no slash exists.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Identifier`; the
//!   parent module owns the shared contract.

/// Split a source row id at its last `/` into shape and member.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	ID: &str,
) -> (String, String) {
	match ID.rsplit_once('/') {
		Some((Head, Tail)) => (Head.to_string(), Tail.to_string()),

		None => ("Root".to_string(), ID.to_string()),
	}
}
