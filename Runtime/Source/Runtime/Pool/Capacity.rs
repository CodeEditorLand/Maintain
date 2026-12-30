//! # Runtime::Pool::Capacity: the sized pools and worker count
//!
//! ## Contract
//!
//! - `Workers::Fn() -> usize`: the worker count resolved by
//!   `Hosted::Execution::Topology::Topology::Maintain()` (`MAINTAIN_WORKERS`
//!   explicit override else memory-aware adaptive sizing).
//! - `Rayon::Fn()` and `Runtime::Fn()`: the rayon and tokio pools sized once
//!   from the same Hosted Maintain topology (mechanism: `OnceLock`).
//!
//! ## Limits
//!
//! - Does not expose a setter and keeps no local cap, machine probe or
//!   environment read: the one sizing owner is `Hosted::Execution::Worker`
//!   through `Hosted::Execution::Topology::Topology::Maintain()`.
//!
//! Schema index: `Capacity` declares its three leaves.

#[path = "Capacity/Rayon.rs"]
pub mod Rayon;

#[path = "Capacity/Runtime.rs"]
pub mod Runtime;

#[path = "Capacity/Workers.rs"]
pub mod Workers;
