//! # DeriveRun::Run::Fingerprint: the projection fingerprints
//!
//! ## Contract
//!
//! - `Schema index`: declares `Behaviour`, `Comments`, `Contract`, `Digest`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Fingerprint/Behaviour.rs"]
pub mod Behaviour;

#[path = "Fingerprint/Comments.rs"]
pub mod Comments;

#[path = "Fingerprint/Contract.rs"]
pub mod Contract;

#[path = "Fingerprint/Digest.rs"]
pub mod Digest;
