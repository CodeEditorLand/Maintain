//! # Fixture::Environment::Scratch::Scratch_Store::Scratch_Counter: monotonic suffix so two poison rows (or two test threads) never share a scratch directory
//!
//! ## Contract
//!
//! - `Const`: monotonic suffix so two poison rows (or two test threads) never
//!   share a scratch directory.
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Scratch::Scratch_Store`; the parent
//!   module owns the shared contract.

/// Monotonic suffix so two poison rows (or two test threads) never share a
/// scratch directory.
pub static Const: std::sync::atomic::AtomicUsize =
	std::sync::atomic::AtomicUsize::new(0);
