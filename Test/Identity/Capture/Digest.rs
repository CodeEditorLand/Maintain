//! # Test::Identity::Capture::Digest: Digest cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `EveryDomainDigestIsLowerCaseHexadecimal`,
//!   `RevisionIsASixtyFourCharacterDigest`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Digest/EveryDomainDigestIsLowerCaseHexadecimal.rs"]
pub mod EveryDomainDigestIsLowerCaseHexadecimal;

#[path = "Digest/RevisionIsASixtyFourCharacterDigest.rs"]
pub mod RevisionIsASixtyFourCharacterDigest;
