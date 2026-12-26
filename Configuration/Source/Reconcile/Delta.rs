//! # Reconcile::Delta: the three ways a receipt can differ from a plan
//!
//! ## Contract
//!
//! - `Struct { Missing, Extra, Changed }`: the three ways a receipt can differ
//!   from a plan.
//! - `Empty::Fn(&Struct) -> bool`: true when all three lists are empty.
//!
//! ## Limits
//!
//! - A plain data shape; `Fn::Fn` fills it.
//!
//! Schema index: this file declares its children and owns `Struct`.

pub mod Empty;

/// The three ways a receipt can differ from a plan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Struct {

	/// Selected, but nothing was observed for it.
	pub Missing:Vec<String>,

	/// Observed, but the plan does not select it.
	pub Extra:Vec<String>,

	/// Selected and observed, with a different digest than expected.
	pub Changed:Vec<String>,
}
