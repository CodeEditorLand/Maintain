//! # Registry::Derivation: derivation gate descriptor, rows and derived inputs
//!
//! ## Contract
//!
//! - `Gate::Struct`: one `Gate::Derivation` outcome descriptor.
//! - `Gates::Fn()`: every `Gate::Derivation` outcome in harness order.
//! - `Inputs::Fn()`: declared inputs of the `derivations` validator (fixed
//!   catalog/ledger files plus every generator and derivation source
//!   directory).
//!
//! ## Limits
//!
//! - Metadata only; the gate runners stay in their modules.

pub mod Gate;

pub mod Gates;

pub(crate) mod Inputs;
