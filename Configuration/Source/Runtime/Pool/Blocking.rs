//! # Runtime::Pool::Blocking: the tokio blocking executors
//!
//! ## Contract
//!
//! - `Async::Fn(Items, Work) -> Type<Vec<Out>>`: run blocking work on the
//!   tokio blocking pool with `Capacity::Limit::Fn` workers.
//! - `Within::Fn(Items, Work, Workers) -> Type<Vec<Out>>`: run blocking work
//!   on at most `Workers` workers, clamped to at least one and at most
//!   `Items.len()`, preserving input order.
//! - `MUST` return `Err(Enum::Refused)` when the tokio runtime is unavailable
//!   or a slot is missing or poisoned.
//!
//! ## Limits
//!
//! - Does not guarantee which failure `Within::Fn` reports when several
//!   workers fail.
//!
//! Schema index: `Blocking` declares its two executor leaves.

pub mod Async;

pub mod Within;
