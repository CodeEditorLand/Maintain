//! # Console::Dispatch::Model::Inspect: Inspect category router
//!
//! ## Contract
//!
//! - Declares the `Inspect` children of `Console::Dispatch::Model`: `Walk`,
//!   `Holes`, `Selection`, `References`, `Families`, `Family`; each is read
//!   from `Model/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Walk.rs"]
pub mod Walk;

#[path = "Holes.rs"]
pub mod Holes;

#[path = "Selection.rs"]
pub mod Selection;

#[path = "References.rs"]
pub mod References;

#[path = "Families.rs"]
pub mod Families;

#[path = "Family.rs"]
pub mod Family;
