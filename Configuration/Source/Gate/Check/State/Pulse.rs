//! # Gate::Check::State::Pulse: Pulse category router
//!
//! ## Contract
//!
//! - Declares the `Pulse` children of `Gate::Check::State`:
//!   `Pulse_Watch_Span`, `Pulse_Ring`; each is read from `State/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Pulse_Watch_Span.rs"]
pub(in crate::Gate) mod Pulse_Watch_Span;

#[path = "Pulse_Ring.rs"]
pub(in crate::Gate) mod Pulse_Ring;
