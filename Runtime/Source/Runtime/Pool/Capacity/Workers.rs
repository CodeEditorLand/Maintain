//! # Runtime::Pool::Capacity::Workers: how many workers this run may start
//!
//! ## Contract
//!
//! - `Fn() -> usize`: the worker count resolved by
//!   `Hosted::Execution::Topology::Topology::Maintain()` (the
//!   `MAINTAIN_WORKERS` explicit override, else memory-aware adaptive sizing
//!   for the Maintain workload).
//!
//! ## Limits
//!
//! - Read on call from the one Hosted owner; this leaf keeps no cap, pool or
//!   environment read of its own.

/// How many workers this run may start.
///
/// Public because the work-stealing walk sizes its deques from the same
/// number, so one Hosted::Execution resolution bounds the pools.
pub fn Fn() -> usize {

	Hosted::Execution::Topology::Topology::Maintain().Rayon.Workers
}
