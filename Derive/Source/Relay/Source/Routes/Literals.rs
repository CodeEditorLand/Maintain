//! # Derive::Relay::Source::Routes::Literals: Collect every string literal of one expression.
//!
//! ## Contract
//!
//! - `RoutesLiterals`: Collect every string literal of one expression.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source::Routes`; the parent module owns the
//!   shared contract.

/// Collect every string literal of one expression.
pub struct RoutesLiterals(pub BBTreeSet<String>);

#[path = "Literals/ImplVisit.rs"]
pub mod ImplVisit;

use bbtree::unsync::BBTreeSet;
