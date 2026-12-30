//! # Facts::Read_Only: Maintain adapter over the shared `Generator::Facts::Read_Only`
//!
//! ## Contract
//!
//! - `Enter() -> Guard` and `Active() -> bool` delegate to the single
//!   thread-local read-only guard in `Generator::Facts::Read_Only`.

/// Restore a thread's previous read-only state on drop.
pub type Guard = ::Generator::Facts::Read_Only::Guard;

/// Mark the current thread read-only until the returned guard drops.
pub fn Enter() -> Guard { ::Generator::Facts::Read_Only::Enter() }

/// Whether the current thread is read-only.
pub fn Active() -> bool { ::Generator::Facts::Read_Only::Active() }
