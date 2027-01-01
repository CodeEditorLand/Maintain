//! # Generator::Validate: the serialisable validator row shared by adapters
//!
//! ## Contract
//!
//! - `CheckRow`: one serialisable validator row (`Check`, `Detail`, `Level`)
//!   shared by Maintain tool adapters and the contract generator.
//!
//! ## Limits
//!
//! - Holds data only; `Maintain::Tools::Derive` owns the projection from a
//!   Maintain `Validate::Report` and `Maintain::Validate` owns the decisions.

/// One serialisable validator row in an adapter output.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CheckRow {

	/// Short check name.
	pub Check: String,

	/// Detail text.
	pub Detail: String,

	/// Severity spelling (`pass`, `error`, `warning`, `info`).
	pub Level: String,
}
