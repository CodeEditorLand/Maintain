//! # Receipt::Type: one observation of one tree
//!
//! ## Contract
//!
//! - `Struct`: one observation of one tree: `Schema`, `Subject`, `Variant`,
//!   `Observed` and `Verdict`.
//!
//! ## Limits
//!
//! - A plain data shape; `Write::Fn`, `Observe::Fn` and `Show::Fn` own its
//!   persistence.

/// One observation of one tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// The schema identifier, `Land.Receipt/0`.
	pub Schema:String,

	/// The tree or subject the receipt names.
	pub Subject:String,

	/// The product variant the observation belongs to.
	pub Variant:String,

	/// Every observed file, sorted by `ID`.
	pub Observed:Vec<Observed::Struct>,

	/// The verdict passed by the caller, or `observed` for a services
	/// receipt.
	pub Verdict:String,
}

use serde::{Deserialize, Serialize};

use super::Observed;
