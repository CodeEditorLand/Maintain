//! # Performance::Metrics::Execution::Lane: one execution lane snapshot row
//!
//! ## Contract
//!
//! - `Struct`: one execution lane snapshot from `Hosted::Execution::Metrics`;
//!   `From<&LaneSnapshot>` projects one snapshot.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// One execution lane snapshot from `Hosted::Execution::Metrics`.
#[derive(
	Clone,
	Copy,
	Debug,
	Default,
	PartialEq,
	Eq,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct Struct {
	pub Capacity: usize,

	pub Active: usize,

	pub Waiting: usize,

	pub Submitted: u64,

	pub Completed: u64,

	pub Panicked: u64,

	pub Dropped: u64,

	pub Rejected: u64,

	pub Blocking: u64,
}

impl From<&Hosted::Execution::Metrics::LaneSnapshot> for Struct {
	fn from(Value: &Hosted::Execution::Metrics::LaneSnapshot) -> Self {
		Struct {
			Capacity: Value.Capacity,

			Active: Value.Active,

			Waiting: Value.Waiting,

			Submitted: Value.Submitted,

			Completed: Value.Completed,

			Panicked: Value.Panicked,

			Dropped: Value.Dropped,

			Rejected: Value.Rejected,

			Blocking: Value.Blocking,
		}
	}
}
