//! # Scenario::Runner::Outcome::Error: build one errored step outcome
//!
//! ## Contract
//!
//! - `Fn`: Builds an `Error` outcome carrying `Text` as the error and no
//!   detail.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Outcome`; the parent module owns the shared
//!   contract.

/// Builds an errored step outcome.
pub(in crate::Runner) fn Fn(Text: String) -> Outcome {
	Outcome { Status: Status::Error, Detail: None, Error: Some(Text) }
}

use crate::Model::Status;
use crate::Runner::Outcome::Struct as Outcome;
