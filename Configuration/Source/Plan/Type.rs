//! # Plan::Type: a frozen resolution
//!
//! ## Contract
//!
//! - `Struct`: a frozen resolution: `Schema`, `Variant`, `Inputs` and
//!   `Selection`.
//!
//! ## Limits
//!
//! - A plain data shape; `Write::Fn` builds it and `Check::Fn` reads it.

/// A frozen resolution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// The schema this plan declares.
	pub Schema:String,

	/// The plan variant.
	pub Variant:String,

	/// The inputs the resolution read.
	pub Inputs:Vec<Input::Struct>,

	/// The subjects selected.
	pub Selection:Vec<Selection::Struct>,
}

use serde::{Deserialize, Serialize};

use super::{Input, Selection};
