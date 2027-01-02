//! # Test::TestImpact::Support: shared scratch fixtures and suite builders
//!
//! ## Contract
//!
//! - `Schema index`: declares `Manifest`, `Temp`, `TypeScript_Suite`,
//!   `Write_Manifests`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Manifest.rs"]
pub mod Manifest;

#[path = "Support/Temp.rs"]
pub mod Temp;

#[path = "Support/TypeScript_Suite.rs"]
pub mod TypeScript_Suite;

#[path = "Support/Write_Manifests.rs"]
pub mod Write_Manifests;
