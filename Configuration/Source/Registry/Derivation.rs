//! # Registry::Derivation: derivation gate descriptor, rows and derived inputs
//!
//! ## Contract
//!
//! - `Gate::Struct`: one `Gate::Derivation` outcome descriptor.
//! - `Gates::Fn()`: every `Gate::Derivation` outcome in harness order.
//! - `Inputs::Fn()`: declared inputs of the `derivations` validator (fixed
//!   catalog/ledger files plus every generator and derivation source
//!   directory).
//! - `Gate_Inputs::Fn(Name)`: inputs derived for each derivation gate from the
//!   generator-registry rows whose `Gate` names it plus fixed harness/extras.
//!
//! ## Limits
//!
//! - Metadata only; the gate runners stay in their modules.

pub mod Gate;

pub mod Gates;

pub(crate) mod Gate_Inputs;

pub(crate) mod Inputs;
