//! # Test::Codegen::DTOGenerator::Manifest: Manifest cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `FamilyManifestDerivesEveryDTO`,
//!   `GeneratedOutputsAreFresh`, `GeneratorIsWiredIntoCodegen`,
//!   `MappedAliasesAreEmitted`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Manifest/FamilyManifestDerivesEveryDTO.rs"]
pub mod FamilyManifestDerivesEveryDTO;

#[path = "Manifest/GeneratedOutputsAreFresh.rs"]
pub mod GeneratedOutputsAreFresh;

#[path = "Manifest/GeneratorIsWiredIntoCodegen.rs"]
pub mod GeneratorIsWiredIntoCodegen;

#[path = "Manifest/MappedAliasesAreEmitted.rs"]
pub mod MappedAliasesAreEmitted;
