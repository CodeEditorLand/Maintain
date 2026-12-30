//! # DeriveReverse::Reverse::Extract::Row::KindGroup: one `RouteKindOverrides` group.
//!
//! ## Contract
//!
//! - `Struct`: one `RouteKindOverrides` group: a reason and the authored kinds
//!   it covers.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Extract::Row`; the parent module owns the
//!   shared contract.

/// One `RouteKindOverrides` group: a reason and the authored kinds it covers.
#[derive(serde::Deserialize)]
pub struct Struct {
	pub Reason:String,

	pub Routes:Vec<KindRow>,
}

use crate::Reverse::Extract::Row::KindRow::Struct as KindRow;
