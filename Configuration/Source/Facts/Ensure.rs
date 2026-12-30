//! # Facts::Ensure: Maintain adapter over the shared `Generator::Facts::Ensure`
//!
//! ## Contract
//!
//! - `Check`, `Auto`, `Auto_With_Mode` and `Auto_Cancellable` delegate the
//!   single ensure protocol to `Generator::Facts::Ensure` with Maintain's
//!   stage-cached Rest runner (`crate::Facts::Rest`) so the task-417 Rest Fact
//!   stage probe and telemetry stay on the Maintain path.
//! - `Auto_Gated` routes through `Facts::Proactor` when this build has the
//!   `Reactor` feature and `LAND_REACTOR_FACTS` is enabled; otherwise `Auto`.
//! - `Effective_Mode` delegates the `LAND_FACTS_MODE`/read-only decision.

/// Result of one ensure call (shared type).
pub type Outcome = ::Generator::Facts::Ensure::Outcome;

/// The Maintain runner: stage-cached Rest Fact probe plus the shared spawn.
pub(crate) struct Maintain_Runner;

impl ::Generator::Facts::Runner for Maintain_Runner {
	fn Run(&self, Root:&Path) -> Result<(), String> {
		crate::Facts::Rest::Run(Root)
	}

	fn Run_Cancellable(&self, Root:&Path, Cancel:&AtomicBool) -> Result<(), String> {
		crate::Facts::Rest::Run_Cancellable(Root, Cancel)
	}
}

/// The effective mode: `auto`, `check` or `off`.
pub(crate) fn Effective_Mode() -> String {
	::Generator::Facts::Ensure::Effective_Mode()
}

/// Verify only; fail with the regeneration instruction when stale.
pub fn Check(Root:&Path) -> Result<Outcome, String> {
	::Generator::Facts::Ensure::Check(Root)
}

/// Verify and, when stale, regenerate through Maintain's stage-cached runner.
pub fn Auto(Root:&Path) -> Result<Outcome, String> {
	::Generator::Facts::Ensure::Auto_With_Runner(Root, &Maintain_Runner)
}

/// Ensure facts, routing through the opt-in `Facts::Proactor` session when this
/// build has the `Reactor` feature and `LAND_REACTOR_FACTS` is enabled;
/// otherwise run `Auto` unchanged.
pub fn Auto_Gated(Root:&Path) -> Result<Outcome, String> {
	#[cfg(feature = "Reactor")]
	{
		if crate::Facts::Proactor::Requested() {
			return crate::Facts::Proactor::Ensure_Sync(Root);
		}
	}

	Auto(Root)
}

/// Verify/regenerate with a mode captured by the caller on its own thread.
pub(crate) fn Auto_With_Mode(
	Root:&Path,

	Requested_Mode:&str,
) -> Result<Outcome, String> {
	::Generator::Facts::Ensure::Auto_With_Mode_And_Runner(
		Root,
		Requested_Mode,
		&Maintain_Runner,
	)
}

/// Verify/regenerate with a captured mode and a cooperative cancel flag.
pub(crate) fn Auto_Cancellable(
	Root:&Path,

	Requested_Mode:&str,

	Cancel:&AtomicBool,
) -> Result<Outcome, String> {
	::Generator::Facts::Ensure::Auto_Cancellable_With_Runner(
		Root,
		Requested_Mode,
		Cancel,
		&Maintain_Runner,
	)
}

use std::{path::Path, sync::atomic::AtomicBool};
