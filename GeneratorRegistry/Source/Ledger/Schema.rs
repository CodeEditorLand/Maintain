//! # GeneratorRegistry::Ledger::Schema: registry schema tag
//!
//! ## Contract
//!
//! - `Const`: the registry schema tag.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Ledger`; the parent barrel owns the shared schema contract.

/// Schema tag of the rendered registry projection.
pub const Const: &str = "Land.GeneratorRegistry/1";
