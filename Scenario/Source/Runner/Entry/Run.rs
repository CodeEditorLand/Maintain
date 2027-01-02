//! # Scenario::Runner::Entry::Run: Runs one scenario to a finalized report through the shared pass-outcome cache; a verified pass replays its cached report and artifacts, failures never cache and negative-control or dry-run scenarios always execute.
//!
//! ## Contract
//!
//! - `Fn`: Runs one scenario to a finalized report through the shared
//!   pass-outcome cache; a verified pass replays its cached report and
//!   artifacts, failures never cache and negative-control or dry-run scenarios
//!   always execute.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Entry`; the parent module owns the shared
//!   contract.

/// Runs one scenario to a finalized report through the shared pass-outcome
/// cache; a verified pass replays its cached report and artifacts, failures
/// never cache and negative-control or dry-run scenarios always execute.
pub fn Fn(
	Land_Root: &Path,

	Scenario: &str,

	DryRun: bool,

	Overrides: &BBTreeMap<String, String>,
) -> Result<Run_Result, String> {
	Run_With_Mode(Land_Root, Scenario, DryRun, Overrides, false)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use crate::Runner::Entry::Run_With_Mode::Fn as Run_With_Mode;
use crate::Runner::RunResult::Struct as Run_Result;
