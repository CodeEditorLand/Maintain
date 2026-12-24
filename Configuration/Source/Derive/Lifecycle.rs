//! # Derive::Lifecycle: run, runtime and stub projection contexts
//!
//! ## Contract
//!
//! - Declares the `Lifecycle` children of `Derive`: `Run`, `Runtime` and
//!   `Stub`; each is read from `Derive/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the projection contexts.

#[path = "Run.rs"]
pub mod Run;

#[path = "Runtime.rs"]
pub mod Runtime;

#[path = "Stub.rs"]
pub mod Stub;
