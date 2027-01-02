//! # Build::Coordinator::Session::Owner::Command: run admission, cancellation and supersede
//!
//! ## Contract
//!
//! - `Run`: admits one run, coalesces it onto the live run for the same plan key,
//!   or refuses it explicitly (busy, closed, writing stage in check mode).
//! - `Cancel`: cancels one live stage operation by its generational key and flips
//!   the run's cooperative token when the key belongs to the active run.
//! - `Cancel_All`: cancels every live stage operation and flips the active run's
//!   token.
//! - `Supersede`: supersedes the live run (`Invalidate` or `Shutdown`): settles
//!   its waiters, marks the running stage `Invalidated`, skips later stages and
//!   cancels the live operation.
//!
//! ## Limits
//!
//! - Admission never waits; refusals are counted and typed.

pub mod Run;

pub mod Cancel;

pub mod Cancel_All;

pub mod Supersede;
