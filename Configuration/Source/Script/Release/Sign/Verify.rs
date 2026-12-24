//! # Script::Release::Sign::Verify: Verify leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Assess`, `Sign`, `Strip`, `VerifySignature`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Assess;

pub mod Sign;

pub mod Strip;

pub mod VerifySignature;
