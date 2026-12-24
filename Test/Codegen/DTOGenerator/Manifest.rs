//! # Test::Codegen::DTOGenerator::Manifest: Manifest cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `FamilyManifestDerivesEveryDto`, `GeneratedOutputsAreFresh`, `GeneratorIsWiredIntoCodegen`, `MappedAliasesAreEmitted`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod FamilyManifestDerivesEveryDto;

pub mod GeneratedOutputsAreFresh;

pub mod GeneratorIsWiredIntoCodegen;

pub mod MappedAliasesAreEmitted;
