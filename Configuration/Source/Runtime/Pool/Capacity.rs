//! # Runtime::Pool::Capacity: the worker limit and the sized pools
//!
//! ## Contract
//!
//! - `Workers::Fn() -> usize`: the worker limit: `MAINTAIN_WORKERS` when it
//!   parses to a positive integer, else the machine's available parallelism,
//!   else 1.
//! - `Limit::Fn() -> usize`: the private worker limit the pools and
//!   `Workers::Fn` share.
//! - `Machine::Fn() -> usize`: the machine's available parallelism.
//! - `Stack::Const`: the 64 MiB stack every rayon worker gets.
//! - `Rayon::Fn()` and `Runtime::Fn()`: the rayon and tokio pools sized once
//!   from `Limit::Fn` (mechanism: `OnceLock`).
//!
//! ## Limits
//!
//! - Does not expose a setter: the limit comes from the environment and the
//!   machine.
//!
//! Schema index: `Capacity` declares its six leaves.

pub mod Limit;

pub mod Machine;

pub mod Rayon;

pub mod Runtime;

pub mod Stack;

pub mod Workers;
