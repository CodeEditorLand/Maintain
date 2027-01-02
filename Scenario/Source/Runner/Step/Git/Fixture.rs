//! # Scenario::Runner::Step::Git::Fixture: Looks up a named Git fixture.
//!
//! ## Contract
//!
//! - `Fn`: Looks up a named Git fixture.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Git`; the parent module owns the
//!   shared contract.

/// Looks up a named Git fixture.
pub(in crate::Runner) fn Fn<'a>(
	State: &'a State,

	Name: &str,
) -> Result<&'a Fixture::Git::Repository, String> {
	let Index = State
		.Git_Index
		.get(Name)
		.copied()
		.ok_or_else(|| format!("unknown git fixture `{Name}`"))?;

	State
		.Git_Fixtures
		.get(Index)
		.ok_or_else(|| format!("unknown git fixture `{Name}`"))
}

use crate::Fixture;
use crate::Runner::State::Struct as State;
