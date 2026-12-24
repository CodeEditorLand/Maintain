//! # Derive::Relay::Source::Routes: the Mountain explicit route keys
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fn` (the route literal reader) and `Literals`
//!   (the `syn` visitor that collects the literals).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Routes/Fn.rs"]
pub mod Fn;

#[path = "Routes/Literals.rs"]
pub mod Literals;
