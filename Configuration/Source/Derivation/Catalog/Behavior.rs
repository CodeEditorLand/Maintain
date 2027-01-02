//! # Derivation::Catalog::Behavior: typed behavior adapters for every catalog derivation
//!
//! ## Contract
//!
//! - Declares the behavior adapter struct, the ordered list and the category routers; each leaf owns one behavior row.
//!
//! ## Limits
//!
//! - Declaration-only router; `Catalog::All::Fn` pairs these adapters with the registry rows.

pub mod Struct;

pub mod List;

pub mod Core;

pub mod Tools;

pub mod Provenance;

pub mod Codegen;

pub mod Policy;

pub mod Product;
