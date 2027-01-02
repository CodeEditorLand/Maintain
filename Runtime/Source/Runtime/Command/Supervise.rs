//! # Runtime::Command::Supervise: restart a console-owning child on a debounced change signal
//!
//! ## Contract
//!
//! - `Fn(Spawn, Generation, Policy) -> Result<Hosted::Process::Outcome::Outcome,
//!   Hosted::Process::Error::Error>`: spawn once through the caller's closure
//!   returning a `Hosted::Process::Child::Child`; while the child runs, poll
//!   `Generation`; when it advances, wait out the debounce quiet period,
//!   terminate the old child tree and spawn a replacement; return the settled
//!   outcome of the child that finally exits on its own. Debounce and
//!   stop-timeout deadlines read one shared `Hosted::Time::System_Clock::System_Clock`
//!   monotonic uptime.
//! - `MUST` restart only when `Generation` advances; a child that exits on its
//!   own is never restarted (mechanism: the `Try_Wait` arm returns first).
//! - `MUST` coalesce a burst of changes: a new generation resets the debounce
//!   window (mechanism: `Decision::Struct::Observe`).
//! - `MUST` cap restarts at `Policy.MaxRestarts` and keep the current child
//!   once the cap is reached (mechanism: `Decision::Action::Exhausted`).
//! - `MUST` bound every wait: the poll sleeps `Policy.Poll`, and stopping an
//!   old child waits at most `Policy.StopTimeout` before starting its
//!   replacement (mechanism: the `Deadline` loop in the `Restart` arm).
//! - `MUST` terminate the running owned child tree when the supervisor leaves
//!   scope, so no orphan outlives the run (mechanism: `Guard::drop` calling
//!   `Hosted::Process::Child::Child::Terminate`).
//!
//! ## Limits
//!
//! - Termination is the `Hosted::Process::Child::Child::Terminate` owned tree kill;
//!   descendants that leave the process group or are re-parented are outside
//!   the tree definition.
//! - The generation counter is the only trigger; there is no native filesystem
//!   event source.
//! - A change is observed within one `Policy.Poll` slice after the producer
//!   increments the counter.
//! - The guard terminates synchronously without waiting for the child to exit,
//!   so unwinding never blocks on a child that ignores termination.
//!
//! Because: a development child should pick up a changed configuration without
//! the developer restarting the run, while a crash or a quiet tree must never
//! turn into a restart loop.

#[path = "Supervise/Decision.rs"]
pub mod Decision;

#[path = "Supervise/Policy.rs"]
pub mod Policy;

/// Spawn one child and supervise it until it exits on its own.
///
/// # Errors
///
/// Returns the Hosted::Process error when the child cannot be spawned or
/// waited on.
pub fn Fn<F>(
	mut Spawn: F,

	Generation: &AtomicU64,

	Policy: &Policy::SupervisePolicy,
) -> Result<Hosted::Process::Outcome::Outcome, Hosted::Process::Error::Error>
where
	F: FnMut() -> Result<Hosted::Process::Child::Child, Hosted::Process::Error::Error>, {
	let mut State = Decision::SuperviseDecisionRow::New(
		Policy,
		Generation.load(Ordering::SeqCst),
	);

	let Clock = Hosted::Time::System_Clock::System_Clock::New();

	let mut Child = Guard(Spawn()?);

	loop {
		match Child.0.Try_Wait() {
			Ok(Some(Outcome)) => return Ok(Outcome),

			Ok(None) => {},

			Err(Cause) => return Err(Cause),
		}

		let Now = Clock.Uptime();

		match State.Observe(Generation.load(Ordering::SeqCst), Now) {
			Decision::Action::Wait => {},

			Decision::Action::Restart => {
				Report::Detail(
					Word::Note,
					&[
						"Hot-reload: configuration changed; restarting the development child",
					],
				);

				Child.0.Terminate();

				let Deadline =
					Clock.Uptime().saturating_add(Policy.StopTimeout);

				loop {
					match Child.0.Try_Wait() {
						Ok(Some(_)) => break,

						Ok(None) => {
							if Clock.Uptime() >= Deadline {
								Report::Detail(
									Word::Note,
									&[
										"Hot-reload: child did not stop before the timeout; starting its replacement",
									],
								);

								break;
							}

							std::thread::sleep(Duration::from_millis(10));
						},

						Err(_) => break,
					}
				}

				Child = Guard(Spawn()?);
			},

			Decision::Action::Exhausted => {
				Report::Detail(
					Word::Note,
					&[&format!(
						"Hot-reload: restart limit {} reached; keeping the current child",
						Policy.MaxRestarts
					)],
				);
			},
		}

		std::thread::sleep(Policy.Poll);
	}
}

/// Terminate the supervised owned child tree when the supervisor leaves scope.
struct Guard(Hosted::Process::Child::Child);

impl Drop for Guard {
	fn drop(&mut self) { self.0.Terminate(); }
}

#[cfg(test)]
mod Tests {
	include!("Supervise/Tests.rs");
}

use std::{
	sync::atomic::{AtomicU64, Ordering},
	time::Duration,
};

use Evidential::Record::Word::Enum::RecordWord as Word;

use crate::Report;
