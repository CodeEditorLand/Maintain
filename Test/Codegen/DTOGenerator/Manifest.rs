//! # Test::Codegen::DTOGenerator::Manifest: Manifest cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `FamilyManifestDerivesEveryDto`,
//!   `GeneratedOutputsAreFresh`, `GeneratorIsWiredIntoCodegen`,
//!   `MappedAliasesAreEmitted`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Manifest/FamilyManifestDerivesEveryDto.rs"]
pub mod FamilyManifestDerivesEveryDto;

#[path = "Manifest/GeneratedOutputsAreFresh.rs"]
pub mod GeneratedOutputsAreFresh;

#[path = "Manifest/GeneratorIsWiredIntoCodegen.rs"]
pub mod GeneratorIsWiredIntoCodegen;

#[path = "Manifest/MappedAliasesAreEmitted.rs"]
pub mod MappedAliasesAreEmitted;
