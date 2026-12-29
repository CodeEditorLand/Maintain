//! # Test::Codegen::ServicesManifest::Manifest: Manifest cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Codegen_DryRun_Unchanged`,
//!   `Manifest_Covers_Declarations`, `Manifest_Facts_Resolve`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Manifest/Codegen_DryRun_Unchanged.rs"]
pub mod Codegen_DryRun_Unchanged;

#[path = "Manifest/Manifest_Covers_Declarations.rs"]
pub mod Manifest_Covers_Declarations;

#[path = "Manifest/Manifest_Facts_Resolve.rs"]
pub mod Manifest_Facts_Resolve;
