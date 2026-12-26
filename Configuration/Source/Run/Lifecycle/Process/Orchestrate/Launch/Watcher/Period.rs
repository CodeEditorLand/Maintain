//! # Run::Lifecycle::Process::Orchestrate::Launch::Watcher::Period: how long the watcher waits between snapshots
//!
//! ## Contract
//!
//! - `Fn() -> Duration`: reads `MAINTAIN_WATCH_INTERVAL_MS` and clamps it to
//!   25–60000 ms, defaulting to 300 ms when the variable is absent or not a
//!   number.
//!
//! ## Limits
//!
//! - Reads the process environment on every call; a running watcher keeps the
//!   period it started with.

/// The snapshot period of a watcher, from `MAINTAIN_WATCH_INTERVAL_MS`.
pub fn Fn() -> Duration {
	let Milliseconds = std::env::var("MAINTAIN_WATCH_INTERVAL_MS")
		.ok()
		.and_then(|Each| Each.trim().parse::<u64>().ok())
		.unwrap_or(300)
		.clamp(25, 60_000);

	Duration::from_millis(Milliseconds)
}

use std::time::Duration;
