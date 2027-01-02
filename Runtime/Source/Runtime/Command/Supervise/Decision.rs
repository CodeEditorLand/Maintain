//! # Runtime::Command::Supervise::Decision: the debounced restart decision
//!
//! ## Contract
//!
//! - `Action`: what the supervisor should do at one poll boundary: `Wait`,
//!   `Restart` or `Exhausted`.
//! - `Struct::New(Policy, Seen)`: starts from an already-observed generation
//!   with no pending change.
//! - `Struct::Observe(Generation, Now) -> Action`: records a generation change
//!   as a pending change, waits for the debounce quiet period, enforces the
//!   cooldown between restarts and the restart budget, and returns `Restart` at
//!   most once per change batch. `Now` is a monotonic uptime reading from the
//!   owner's injected `Hosted::Time::Clock::Clock`.
//!
//! ## Limits
//!
//! - Pure decision state: performs no I/O and spawns or stops nothing.
//! - A new generation during the debounce resets the quiet period; a new
//!   generation during the cooldown waits for the cooldown to pass.

/// What the supervisor should do at one poll boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
	/// Nothing to restart yet.
	Wait,

	/// Stop the current child and spawn a replacement now.
	Restart,

	/// The restart budget is spent; keep the current child.
	Exhausted,
}

/// The debounced restart state of one supervised child.
#[derive(Clone)]
pub struct SuperviseDecisionRow {
	/// The bounds and timing this state enforces.
	Policy: super::Policy::SupervisePolicy,

	/// The last observed change generation.
	Seen: u64,

	/// When the latest generation change was observed, while a batch is
	/// waiting out its debounce.
	Pending: Option<Duration>,

	/// How many restarts have been decided so far.
	Restarts: usize,

	/// When the last restart was decided.
	LastRestart: Option<Duration>,
}

impl SuperviseDecisionRow {
	/// Start from an already-observed generation with no pending change.
	pub fn New(Policy: &super::Policy::SupervisePolicy, Seen: u64) -> Self {
		Self {
			Policy: Policy.clone(),

			Seen,

			Pending: None,

			Restarts: 0,

			LastRestart: None,
		}
	}

	/// Observe one generation at one instant and decide what to do.
	pub fn Observe(&mut self, Generation: u64, Now: Duration) -> Action {
		if Generation != self.Seen {
			self.Seen = Generation;

			self.Pending = Some(Now);
		}

		if Now.saturating_sub(match self.Pending {
			Some(It) => It,

			None => return Action::Wait,
		}) < self.Policy.Debounce
		{
			return Action::Wait;
		}

		if let Some(Last) = self.LastRestart {
			if Now.saturating_sub(Last) < self.Policy.Cooldown {
				return Action::Wait;
			}
		}

		if self.Restarts >= self.Policy.MaxRestarts {
			self.Pending = None;

			return Action::Exhausted;
		}

		self.Restarts += 1;

		self.LastRestart = Some(Now);

		self.Pending = None;

		Action::Restart
	}
}

// Canonical RuntimeSuperviseDecisionRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	SuperviseDecisionRowKind,
	"RuntimeSuperviseDecisionRow",
	SuperviseDecisionRow,
	Columns = ["Policy", "Seen", "Pending", "Restarts", "LastRestart"]
);

/// Canonical Container row for one SuperviseDecisionRow.
pub type SuperviseDecisionRowContainer = Carrier::Row<SuperviseDecisionRowKind>;

impl SuperviseDecisionRow {
	/// Wraps this SuperviseDecisionRow row as one canonical Container row.
	pub fn As_Container(&self) -> SuperviseDecisionRowContainer {
		SuperviseDecisionRowContainer::From_Body(
			format!("RuntimeSuperviseDecisionRow:{}", self.Seen),
			self.clone(),
		)
	}
}

use std::time::Duration;
