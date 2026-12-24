//! # Manifest::Cargo::Scan::Values: Values category router
//!
//! ## Contract
//!
//! - Declares the `Values` children of `Manifest::Cargo::Scan`: `Quote`,
//!   `Quoted`, `Value`, `Inline`; each is read from `Scan/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Quote.rs"]
pub(in crate::Manifest::Cargo) mod Quote;

#[path = "Quoted.rs"]
pub(in crate::Manifest::Cargo) mod Quoted;

#[path = "Value.rs"]
pub(in crate::Manifest::Cargo) mod Value;

#[path = "Inline.rs"]
pub(in crate::Manifest::Cargo) mod Inline;
