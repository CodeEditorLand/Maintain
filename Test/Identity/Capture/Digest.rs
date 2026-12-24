//! # Test::Identity::Capture::Digest: Digest cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `EveryDomainDigestIsLowerCaseHexadecimal`, `RevisionIsASixtyFourCharacterDigest`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod EveryDomainDigestIsLowerCaseHexadecimal;

pub mod RevisionIsASixtyFourCharacterDigest;
