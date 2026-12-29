//! # Runtime::Pool::Ordered: the ordered rayon executors
//!
//! ## Contract
//!
//! - `Fn::Fn(Items, Work) -> Type<Vec<Out>>`: run CPU or file work on the rayon
//!   pool, preserving input order and returning the first error in input order.
//! - `Each::Fn(Items, Work) -> Result<Vec<Out>, Cause>`: the same ordered
//!   executor for a work closure with its own error type.
//! - `MUST` preserve input order in every returned `Vec` (mechanism: ordered
//!   `collect` in both children).
//! - `MUST` run sequentially when the rayon pool cannot be built (mechanism:
//!   the `None` arm of `match Capacity::Rayon::Fn()`).
//!
//! ## Limits
//!
//! - Does not cancel work after one item fails; all items are evaluated before
//!   the first error is returned.
//!
//! Schema index: `Ordered` declares its two executor leaves.

#[path = "Ordered/Each.rs"]
pub mod Each;

#[path = "Ordered/Fn.rs"]
pub mod Fn;
