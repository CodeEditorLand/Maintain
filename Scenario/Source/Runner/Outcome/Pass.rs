//! # Scenario::Runner::Outcome::Pass: build one passed step outcome
//!
//! ## Contract
//!
//! - `Fn`: Builds a `Pass` outcome carrying `Detail` and no error.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Outcome`; the parent module owns the shared
//!   contract.

/// Builds a passed step outcome.
pub(in crate::Runner) fn Fn(Detail: String) -> Outcome {
	Outcome { Status: Status::Pass, Detail: Some(Detail), Error: None }
}

use crate::Model::Status;
use crate::Runner::Outcome::Struct as Outcome;
