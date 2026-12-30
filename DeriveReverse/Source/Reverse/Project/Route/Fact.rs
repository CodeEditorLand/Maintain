//! # DeriveReverse::Reverse::Project::Route::Fact: one derived reverse route fact.
//!
//! ## Contract
//!
//! - `Struct`: one derived reverse route fact.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Route`; the parent module owns the
//!   shared contract.

/// One derived reverse route fact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The Mountain/Sky wire key.
	pub Key:String,

	/// `Notification` or `Request`.
	pub Kind:String,

	/// The ext-host proxy shape (a `|` union for a dynamic selector).
	pub Shape:String,

	/// The ext-host proxy method (a `|` union for a dynamic selector).
	pub Proxy:String,
}

use serde::{Deserialize, Serialize};
