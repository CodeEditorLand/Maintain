//! # Build::Coordinator::Session::Owner::Settlement: run settlement and waiter replies
//!
//! ## Contract
//!
//! - `Complete_Run`: settles the active run as completed and replies with its typed
//!   report.
//! - `Fail_Run`: settles the active run in a non-completed outcome, records its
//!   ledger row and event, replies to every waiter and keeps the final view in
//!   `Last`.
//!
//! ## Limits
//!
//! - Every settlement publishes through `Publish`; waiters receive a cloned report
//!   or error exactly once.

pub mod Complete_Run;

pub mod Fail_Run;
