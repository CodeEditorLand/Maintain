//! # Performance::Metrics::Why_Row: one why-rebuilt reason count
//!
//! ## Contract
//!
//! - `Why_Row`: one sorted cache why-rebuilt reason and count used by stage,
//!   package and verification metrics rows.
//! - `Merge_Why`: merges one histogram into a sorted target histogram.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// One why-rebuilt reason count.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Why_Row {
	/// Canonical `Hosted::Stage::Why_Rebuilt::As_Str` reason.
	pub Reason: String,

	/// Number of stage runs with this reason.
	pub Count: u64,
}

/// Merge one why-rebuilt histogram into a sorted target histogram.
pub fn Merge_Why(Target: &mut Vec<Why_Row>, Why: &[Why_Row]) {
	for Each in Why {
		match Target.iter_mut().find(|Row| Row.Reason == Each.Reason) {
			Some(Row) => Row.Count += Each.Count,

			None => Target.push(Each.clone()),
		}
	}

	Target.sort_by(|Left, Right| Left.Reason.cmp(&Right.Reason));
}
