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
//!   run blocking work on the tokio blocking pool with `Capacity::Workers::Fn`
//!   workers.
//! - `Blocking::Within::Fn(Items:Vec<Item>, Work:Arc<Work>, Workers:usize) ->
//!   Type<Vec<Out>>`: run blocking work on at most `Workers` workers, clamped
//!   to at least one and at most `Items.len()`, preserving input order.
//! - `Capacity::Workers::Fn() -> usize`: the worker count resolved by
//!   `Hosted::Execution::Topology::Topology::Maintain()`: the
//!   `MAINTAIN_WORKERS` explicit override clamped to CPU parallelism, else
//!   memory-aware adaptive sizing for the Maintain workload.
//! - `MUST` preserve input order in every returned `Vec` (mechanism: ordered
//!   `collect` in `Ordered::Fn::Fn`/`Ordered::Each::Fn` and input-order handle
//!   awaiting in `Blocking::Within::Fn`).
//! - `MUST` report an error after the workers join rather than drop it;
//!   `Ordered::Fn::Fn`/`Ordered::Each::Fn` return the first failure in input
//!   order and `Blocking::Within::Fn` returns the first failure in input order.
//! - `MUST` size the rayon and tokio pools once from
//!   `Hosted::Execution::Topology::Topology::Maintain()` (mechanism:
//!   `OnceLock`).
//! - `MUST` give every rayon worker the shared 64 MiB stack
//!   (`Hosted::Execution::Topology::RAYON_STACK_BYTES`): parsing a deeply
//!   nested source recurses past the 2 MiB default only when the whole tree is
//!   walked on the pool.
//! - `MUST` run sequentially when the rayon pool cannot be built (mechanism:
//!   the `None` arm of `match Capacity::Rayon::Fn()` in `Ordered::Fn::Fn` and
//!   `Ordered::Each::Fn`).
//! - `MUST` return `Err(Enum::Refused)` when the tokio runtime is unavailable
//!   or a slot is missing or poisoned (mechanism: `M!(Let_Some(...))` and the
//!   `Hosted::Execution` lane admission).
//! - Refuses unbounded threads: workers are bounded by the Hosted Maintain
//!   topology or the passed `Workers` (mechanism: `Hosted::Execution::Worker`
//!   resolution, `worker_threads` and the `Hosted::Execution::Handle` lane
//!   permits).
//!
//! ## Limits
//!
//! - Does not guarantee which failure `Blocking::Within::Fn` reports when
//!   several workers fail simultaneously; it reports the first failure in input
//!   order after every item settles.
//! - Does not cancel other workers after one item fails in
//!   `Blocking::Within::Fn`; every item is attempted.
//! - Does not bound memory: `Blocking::Within::Fn` keeps every item clone and
//!   output slot in memory for the whole batch.
//!
//! Implementation detail: `Capacity::{Rayon,Runtime,Workers}` are the private
//! pool helpers shared by the ordered and blocking executors and the walk.

#[path = "Pool/Blocking.rs"]
pub mod Blocking;

#[path = "Pool/Capacity.rs"]
pub mod Capacity;

#[path = "Pool/Ordered.rs"]
pub mod Ordered;
