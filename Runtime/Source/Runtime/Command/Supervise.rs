//! # Runtime::Command::Supervise: restart a console-owning child on a debounced change signal
//!
//! ## Contract
//!
//! - `Fn(Spawn, Generation, Policy) -> io::Result<ExitStatus>`: spawn once;
//!   while the child runs, poll `Generation`; when it advances, wait out the
//!   debounce quiet period, stop the old child, and spawn a replacement; return
//!   the exit status of the child that finally exits on its own. Debounce and
//!   stop-timeout deadlines read one shared `Hosted::Time::System_Clock`
//!   monotonic uptime.
//! - `MUST` restart only when `Generation` advances; a child that exits on its
//!   own is never restarted (mechanism: the `try_wait` arm returns first).
//! - `MUST` coalesce a burst of changes: a new generation resets the debounce
//!   window (mechanism: `Decision::Struct::Observe`).
//! - `MUST` cap restarts at `Policy.MaxRestarts` and keep the current child
//!   once the cap is reached (mechanism: `Decision::Action::Exhausted`).
//! - `MUST` bound every wait: the poll sleeps `Policy.Poll`, and stopping an
//!   old child waits at most `Policy.StopTimeout` before starting its
//!   replacement (mechanism: the `Deadline` loop in the `Restart` arm).
//! - `MUST` kill the running child when the supervisor leaves scope, so no
//!   orphan outlives the run (mechanism: `Guard::drop`).
//!
//! ## Limits
//!
//! - Kills only the direct child; a grandchild the child started is not
//!   enumerated or killed.
//! - The generation counter is the only trigger; there is no native filesystem
//!   event source.
//! - A change is observed within one `Policy.Poll` slice after the producer
//!   increments the counter.
//! - The guard kills without waiting, so unwinding never blocks on a child that
//!   ignores termination.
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
/// Returns the I/O error when the child cannot be spawned or waited on.
pub fn Fn<F>(
	mut Spawn:F,

	Generation:&AtomicU64,

	Policy:&Policy::Struct,
) -> std::io::Result<std::process::ExitStatus>
where
	F: FnMut() -> std::io::Result<std::process::Child>, {
	let mut State =
		Decision::Struct::New(Policy, Generation.load(Ordering::SeqCst));

	let Clock = Hosted::Time::System_Clock::New();

	let mut Child = Guard(Spawn()?);

	loop {
		match Child.0.try_wait() {
			Ok(Some(Status)) => return Ok(Status),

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

				let _ = Child.0.kill();

				let Deadline =
					Clock.Uptime().saturating_add(Policy.StopTimeout);

				loop {
					match Child.0.try_wait() {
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

/// Kill the supervised child when the supervisor leaves scope.
struct Guard(std::process::Child);

impl Drop for Guard {
	fn drop(&mut self) { let _ = self.0.kill(); }
}

#[cfg(test)]
mod Tests {
	include!("Supervise/Tests.rs");
}

use std::{
	sync::atomic::{AtomicU64, Ordering},
	time::Duration,
};

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Report;
