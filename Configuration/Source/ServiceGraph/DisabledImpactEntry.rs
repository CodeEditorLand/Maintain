//! # ServiceGraph::DisabledImpactEntry: a service left without registrant by disabled modules
//!
//! ## Contract
//!
//! - `Struct`: `service`, the disabled `registrants`, and the outside
//!   `consumersOutside` that would remain.
//!
//! ## Limits
//!
//! - Advisory impact row; not a build instruction.

/// One disabled-module impact row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Struct {

	pub service:String,

	pub registrants:Vec<String>,

	pub consumersOutside:Vec<String>,
}
