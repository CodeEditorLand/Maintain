//! # Derive::Run::Fingerprint: the projection fingerprints
//!
//! ## Contract
//!
//! - `Schema index`: declares `Behaviour`, `Comments`, `Contract`, `Digest`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Behaviour;

pub mod Comments;

pub mod Contract;

pub mod Digest;
