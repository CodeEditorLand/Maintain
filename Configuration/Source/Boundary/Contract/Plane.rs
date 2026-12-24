//! # Boundary::Contract::Plane: the plane Maintain belongs to
//!
//! ## Contract
//!
//! - `Const:&str`: `"Maintenance"` - Maintain is the maintenance/control plane,
//!   not a Product Element, Research/Driver, Probe, Parity agent or Water/Route
//!   owner.
//!
//! ## Limits
//!
//! - A constant; `Report::Summary::Detail` prints it.

/// The plane Maintain belongs to.
pub const Const:&str = "Maintenance";
