//! # Test::Knowledge::Reconcile::Refuse: Refuse cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `BareNameReceiptIsLegacy`, `ForeignProjection`,
//!   `SameNameDifferentGenerationIsRefused`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Refuse/BareNameReceiptIsLegacy.rs"]
pub mod BareNameReceiptIsLegacy;

#[path = "Refuse/ForeignProjection.rs"]
pub mod ForeignProjection;

#[path = "Refuse/SameNameDifferentGenerationIsRefused.rs"]
pub mod SameNameDifferentGenerationIsRefused;
