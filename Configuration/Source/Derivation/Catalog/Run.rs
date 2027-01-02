//! # Derivation::Catalog::Run: domain run helpers
//!
//! ## Contract
//!
//! - Declares the run-helper category routers; each leaf derives one domain and returns its certificate.
//!
//! ## Limits
//!
//! - Declaration-only router.

pub mod Core;

pub mod Tools;

pub mod Provenance;

pub mod Codegen;

pub mod Policy;

pub mod Product;
