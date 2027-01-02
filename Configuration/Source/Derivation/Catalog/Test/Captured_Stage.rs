//! # Derivation::Catalog::Test::Captured_Stage: newest captured stage record with a given name
//!
//! ## Contract
//!
//! - `Fn(Stage: &str) -> Hosted::Stage::Record`: returns the last captured stage record matching the stage name or panics.
//!
//! ## Limits
//!
//! - Test-only helper.

pub(super) fn Fn(Stage: &str) -> Hosted::Stage::Record {
	CAPTURED
		.lock()
		.unwrap_or_else(|Each| Each.into_inner())
		.iter()
		.rev()
		.find(|Each| Each.Stage == Stage)
		.cloned()
		.unwrap_or_else(|| panic!("stage record {Stage} missing"))
}

use super::Captured::CAPTURED;
