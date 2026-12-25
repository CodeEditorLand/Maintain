//! # Derive::Relay::Source::Routes::Literals: Collect every string literal of one expression.
//!
//! ## Contract
//!
//! - `Struct`: Collect every string literal of one expression.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source::Routes`; the parent module owns the
//!   shared contract.

/// Collect every string literal of one expression.
pub(crate) struct Struct(pub(crate) BTreeSet<String>);

#[path = "Literals/ImplVisit.rs"]
pub mod ImplVisit;

use std::collections::BTreeSet;
