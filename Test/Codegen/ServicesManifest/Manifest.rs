//! # Test::Codegen::ServicesManifest::Manifest: Manifest cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Codegen_DryRun_Unchanged`, `Manifest_Covers_Declarations`, `Manifest_Facts_Resolve`, `Parity_Gate_Passes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Codegen_DryRun_Unchanged;

pub mod Manifest_Covers_Declarations;

pub mod Manifest_Facts_Resolve;

pub mod Parity_Gate_Passes;
