//! # Derive::Lifecycle: run and runtime projection contexts
//!
//! ## Contract
//!
//! - Declares the `Lifecycle` children of `Derive` that stay in Maintain:
//!   `Run` and `Runtime`; each is read from `Derive/<Child>.rs`.
//! - `Stub` is a self-contained derivation context owned by the `Derive` leaf
//!   crate and consumed as `::Derive::Stub`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the projection contexts.

#[path = "Run.rs"]
pub mod Run;

#[path = "Runtime.rs"]
pub mod Runtime;
