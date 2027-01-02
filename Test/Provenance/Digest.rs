//! # Test::Provenance::Digest: file and typed store selector digest cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `DigestsAreRealSHA256`,
//!   `EveryDeclaredStoreSelectorResolvesToARealTableDigest`,
//!   `StoreSelectorsDigestTheirTypedTableRows`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Digest/DigestsAreRealSHA256.rs"]
pub mod DigestsAreRealSHA256;

#[path = "Digest/EveryDeclaredStoreSelectorResolvesToARealTableDigest.rs"]
pub mod EveryDeclaredStoreSelectorResolvesToARealTableDigest;

#[path = "Digest/StoreSelectorsDigestTheirTypedTableRows.rs"]
pub mod StoreSelectorsDigestTheirTypedTableRows;
