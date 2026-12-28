//! # Facts::Read_Only: thread-local check-mode guard for the facts prelude
//!
//! ## Contract
//!
//! - `Enter() -> Guard`: marks the current thread read-only until the guard
//!   drops (nesting restores the previous value).
//! - `Active() -> bool`: whether the current thread is read-only.
//! - While active, `Facts::Ensure::Auto` behaves like `Ensure::Check`: it
//!   verifies and fails with the regeneration instruction, never writes and
//!   never spawns `Rest.exe Fact`.
//!
//! ## Limits
//!
//! - Thread-local: a derivation that spawns work onto another thread must enter
//!   the guard on that thread too. The read-only validator and explicit
//!   `Ensure::Check` do not depend on the guard.

use std::cell::Cell;

thread_local! {
	static READ_ONLY:Cell<bool> = const { Cell::new(false) };
}

/// Restore a thread's previous read-only state on drop.
pub struct Guard {

	Previous:bool,
}

impl Drop for Guard {

	fn drop(&mut self) { READ_ONLY.with(|Each| Each.set(self.Previous)); }
}

/// Mark the current thread read-only until the returned guard drops.
pub fn Enter() -> Guard {

	let Previous = READ_ONLY.with(|Each| Each.replace(true));

	Guard { Previous }
}

/// Whether the current thread is read-only.
pub fn Active() -> bool { READ_ONLY.with(|Each| Each.get()) }
