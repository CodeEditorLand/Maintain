//! # Runtime::Pool::Blocking: the tokio blocking executors
//!
//! ## Contract
//!
//! - `Async::Fn(Items, Work) -> Type<Vec<Out>>`: run blocking work on the tokio
//!   blocking pool with `Capacity::Workers::Fn` workers.
//! - `Within::Fn(Items, Work, Workers) -> Type<Vec<Out>>`: run blocking work on
//!   at most `Workers` workers through one bounded `Hosted::Execution` lane,
//!   clamped to at least one and at most `Items.len()`, preserving input order.
//! - `MUST` return `Err(Enum::Refused)` when the tokio runtime is unavailable
//!   or a worker panics.
//!
//! ## Limits
//!
//! - Does not cancel other workers after one item fails; `Within::Fn` reports
//!   the first failure in input order after every item settles.
//!
//! Schema index: `Blocking` declares its two executor leaves.

#[path = "Blocking/Async.rs"]
pub mod Async;

#[path = "Blocking/Within.rs"]
pub mod Within;
