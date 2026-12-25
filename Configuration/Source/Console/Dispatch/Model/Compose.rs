//! # Console::Dispatch::Model::Compose: Compose category router
//!
//! ## Contract
//!
//! - Declares the `Compose` children of `Console::Dispatch::Model`:
//!   `Compositions`, `Derived`, `Substitutions`, `Decisions`; each is read from
//!   `Model/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Compositions.rs"]
pub mod Compositions;

#[path = "Derived.rs"]
pub mod Derived;

#[path = "Substitutions.rs"]
pub mod Substitutions;

#[path = "Decisions.rs"]
pub mod Decisions;
