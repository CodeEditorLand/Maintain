//! # Test::Codegen::DTOGenerator::Manifest: Manifest cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `FamilyManifestDerivesEveryDTO` and
//!   `MappedAliasesAreEmitted`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Manifest/FamilyManifestDerivesEveryDTO.rs"]
pub mod FamilyManifestDerivesEveryDTO;

#[path = "Manifest/MappedAliasesAreEmitted.rs"]
pub mod MappedAliasesAreEmitted;
