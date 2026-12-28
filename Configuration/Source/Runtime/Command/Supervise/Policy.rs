//! # Runtime::Command::Supervise::Policy: the timing and restart bounds of one supervised child
//!
//! ## Contract
//!
//! - `Struct`: the debounce quiet period, the poll slice, the minimum cooldown
//!   between restarts, the stop timeout and the maximum number of restarts.
//! - `Fn() -> Struct`: the default policy: 300 ms debounce, 50 ms poll, 500 ms
//!   cooldown, 2 s stop timeout and at most 16 restarts.
//!
//! ## Limits
//!
//! - Reads no environment variable; a supervisor keeps the policy it started
//!   with.

/// The timing and restart bounds of one supervised child.
#[derive(Clone, Debug)]
pub struct Struct {

	/// How long the generation must stay quiet before a restart.
	pub Debounce:Duration,

	/// How long the supervisor sleeps between child and generation checks.
	pub Poll:Duration,

	/// The minimum time between two restarts.
	pub Cooldown:Duration,

	/// How long stopping an old child may take before its replacement starts.
	pub StopTimeout:Duration,

	/// The maximum number of restarts before the supervisor keeps the current
	/// child.
	pub MaxRestarts:usize,
}

/// The default supervision policy.
pub fn Fn() -> Struct {

	Struct {
		Debounce:Duration::from_millis(300),

		Poll:Duration::from_millis(50),

		Cooldown:Duration::from_millis(500),

		StopTimeout:Duration::from_secs(2),

		MaxRestarts:16,
	}
}

use std::time::Duration;
