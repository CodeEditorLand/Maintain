//! # Scenario::Runner::Outcome::Fail: build one failed step outcome
//!
//! ## Contract
//!
//! - `Fn`: Builds a `Fail` outcome carrying `Detail` and no error.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Outcome`; the parent module owns the shared
//!   contract.

/// Builds a failed step outcome.
pub(in crate::Runner) fn Fn(Detail: String) -> Outcome {
	Outcome { Status: Status::Fail, Detail: Some(Detail), Error: None }
}

use crate::Model::Status;
use crate::Runner::Outcome::Struct as Outcome;
