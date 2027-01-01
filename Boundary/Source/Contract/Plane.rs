//! # Boundary::Contract::Plane: the plane Maintain belongs to
//!
//! ## Contract
//!
//! - `Const:&str`: `"Maintenance"` - Maintain is the maintenance/control plane,
//!   not a Product Element, Research/Driver, Probe or Parity agent; `Water` is
//!   a retired research archive excluded from the root Cargo workspace.
//!
//! ## Limits
//!
//! - A constant; `Report::Summary::Detail` prints it.

/// The plane Maintain belongs to.
pub const Const: &str = "Maintenance";
