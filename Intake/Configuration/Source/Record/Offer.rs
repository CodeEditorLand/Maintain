//! # Intake::Record::Offer: what Maintain derived for a demand
//!
//! ## Contract
//!
//! - `Struct`: what Maintain derived for a demand; immutable once published.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record`; the parent module owns the shared contract.

/// What Maintain derived for a demand. Immutable once published.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Struct {

	/// The protocol schema identity.
	pub Schema:String,

	/// The build identity the offer is scoped to.
	pub Context:Context,

	/// The hash of the `Require` document that produced it.
	pub RequireHash:String,

	/// The demand name.
	pub Demand:String,

	/// The pinned upstream revision.
	pub Revision:String,

	/// The derived projection as JSON.
	pub Projection:Value,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use crate::Record::Context::Struct as Context;
