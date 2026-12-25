//! # Runtime::Pool: the executors every parallel pass shares
//!
//! ## Contract
//!
//! - `Ordered::Fn::Fn(Items:&[Item], Work:Work) -> Type<Vec<Out>>`: run CPU or
//!   file work on the rayon pool, preserving input order and returning the
//!   first error in input order.
//! - `Ordered::Each::Fn(Items:&[Item], Work:Work) -> Result<Vec<Out>, Cause>`:
//!   the same ordered executor for a work closure with its own error type.
//! - `Blocking::Async::Fn(Items:Vec<Item>, Work:Arc<Work>) -> Type<Vec<Out>>`:
//!   run blocking work on the tokio blocking pool with `Capacity::Limit::Fn`
//!   workers.
//! - `Blocking::Within::Fn(Items:Vec<Item>, Work:Arc<Work>, Workers:usize) ->
//!   Type<Vec<Out>>`: run blocking work on at most `Workers` workers, clamped
//!   to at least one and at most `Items.len()`, preserving input order.
//! - `Capacity::Workers::Fn() -> usize`: the worker limit: `MAINTAIN_WORKERS`
//!   when it parses to a positive integer, else the machine's available
//!   parallelism, else 1.
//! - `MUST` preserve input order in every returned `Vec` (mechanism: ordered
//!   `collect` in `Ordered::Fn::Fn`/`Ordered::Each::Fn` and index-addressed
//!   `Slots` in `Blocking::Within::Fn`).
//! - `MUST` report an error after the workers join rather than drop it;
//!   `Ordered::Fn::Fn`/`Ordered::Each::Fn` return the first failure in input
//!   order and `Blocking::Within::Fn` returns a failure recorded in `Failure`
//!   (mechanism: `Result` and the `Failure` mutex).
//! - `MUST` size the rayon and tokio pools once from `Capacity::Limit::Fn`
//!   (mechanism: `OnceLock`).
//! - `MUST` give every rayon worker a 64 MiB stack (mechanism:
//!   `Capacity::Stack::Const`): parsing a deeply nested source recurses past
//!   the 2 MiB default only when the whole tree is walked on the pool.
//! - `MUST` run sequentially when the rayon pool cannot be built (mechanism:
//!   the `None` arm of `match Capacity::Rayon::Fn()` in `Ordered::Fn::Fn` and
//!   `Ordered::Each::Fn`).
//! - `MUST` return `Err(Enum::Refused)` when the tokio runtime is unavailable
//!   or a slot is missing or poisoned (mechanism: `M!(Let_Some(...))` and the
//!   slot `match` arms).
//! - Refuses unbounded threads: workers are bounded by `Capacity::Limit::Fn` or
//!   the passed `Workers` (mechanism: `ThreadPoolBuilder::num_threads`,
//!   `worker_threads` and the `Workers` loop).
//!
//! ## Limits
//!
//! - Does not guarantee which failure `Blocking::Within::Fn` reports when
//!   several workers fail; it stores whichever error last locks `Failure`.
//! - Does not cancel other workers after one item fails in
//!   `Blocking::Within::Fn`; the failing worker stops and the others keep
//!   draining the queue.
//! - Does not bound memory: `Blocking::Within::Fn` keeps every item clone and
//!   output slot in memory for the whole batch.
//!
//! Implementation detail: `Capacity::{Limit,Machine,Rayon,Runtime}` and
//! `Capacity::Stack` are the private pool helpers shared by the ordered and
//! blocking executors and `Capacity::Workers`.

pub mod Blocking;

pub mod Capacity;

pub mod Ordered;
