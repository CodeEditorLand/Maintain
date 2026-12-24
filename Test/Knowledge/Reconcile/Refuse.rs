//! # Test::Knowledge::Reconcile::Refuse: Refuse cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `BareNameReceiptIsLegacy`, `ForeignProjection`, `SameNameDifferentGenerationIsRefused`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod BareNameReceiptIsLegacy;

pub mod ForeignProjection;

pub mod SameNameDifferentGenerationIsRefused;
