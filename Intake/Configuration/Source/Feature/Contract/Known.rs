//! # Feature::Contract::Known: every mechanism the graph knows
//!
//! ## Contract
//!
//! - `Fn() -> Vec<&'static str>`: every mechanism in `Graph`, sorted.
//!
//! ## Limits
//!
//! - One leaf of `Feature::Contract`; the parent module owns the shared
//!   contract.

/// Every mechanism the graph knows, sorted.
pub fn Fn() -> Vec<&'static str> {

	let mut Out:Vec<&'static str> =
		super::Graph::Const.iter().map(|Each| Each.0).collect();

	Out.sort();

	Out
}
