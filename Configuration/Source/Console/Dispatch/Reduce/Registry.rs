//! # Console::Dispatch::Reduce::Registry: Registry category router
//!
//! ## Contract
//!
//! - Declares the `Registry` children of `Console::Dispatch::Reduce`:
//!   `Reduction`, `Reductions`, `Reducers`, `Feature`, `Features`, `Reduce`;
//!   each is read from `Reduce/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Reduction.rs"]
pub mod Reduction;

#[path = "Reductions.rs"]
pub mod Reductions;

#[path = "Reducers.rs"]
pub mod Reducers;

#[path = "Feature.rs"]
pub mod Feature;

#[path = "Features.rs"]
pub mod Features;

#[path = "Reduce.rs"]
pub mod Reduce;
