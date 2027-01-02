//! # CodegenServices::Services::Record::Manifest::Row::CelServicesProbe: the authored `CelServicesProbe` bag row
//!
//! ## Contract
//!
//! - `Bag::Fn(): Row` returns the authored `CelServicesProbe` bag row verbatim
//!   from `Services.d.ts`: its name, kind, doc, fact reference, derivation,
//!   members (`Members::Fn`) and bag keys (`BagKeys::All::Fn`).
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.
//!
//! ## Hierarchy
//!
//! - `Bag`: the `Row` assembly leaf (`Fn() -> Row`).
//! - `Members`: the one index-signature `Member` leaf.
//! - `BagKeys`: router over the ordered `Part01`-`Part08` `BagKey` row leaves and
//!   the `All` concatenation leaf.

pub mod Bag;

pub mod BagKeys;

pub mod Members;
