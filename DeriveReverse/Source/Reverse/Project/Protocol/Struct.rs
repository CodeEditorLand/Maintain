//! # DeriveReverse::Reverse::Project::Protocol::Struct: the selected ExtHost protocol projection
//!
//! ## Contract
//!
//! - `Struct`: the `ExtHost*` proxy rows and the `ExtHost*` interface shape
//!   rows selected from the Rest fact rows.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Protocol`; the parent module owns
//!   the shared contract.

/// The selected ExtHost protocol projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The `ExtHost*` proxy rows, sorted by `ID` then `Interface`.
	pub Proxies:Vec<Proxy::Struct>,

	/// The `ExtHost*` interface shape rows, sorted by `Name`.
	pub Shapes:Vec<Shape::Struct>,
}

use crate::Reverse::Project::Protocol::{Proxy, Shape};
