//! # Scenario::Runner::Outcome::Skip: build one skipped step outcome
//!
//! ## Contract
//!
//! - `Fn`: Builds a `Skip` outcome carrying `Detail` and no error.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Outcome`; the parent module owns the shared
//!   contract.

/// Builds a skipped step outcome.
pub(in crate::Runner) fn Fn(Detail: String) -> Outcome {
	Outcome { Status: Status::Skip, Detail: Some(Detail), Error: None }
}

use crate::Model::Status;
use crate::Runner::Outcome::Struct as Outcome;
