//! # Test::Codegen::DTOGenerator::TypeScript: TypeScript cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `MountainAliasesAreCompiled`; manual-emission
//!   source checks live in the generation emission gate fixtures.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "TypeScript/MountainAliasesAreCompiled.rs"]
pub mod MountainAliasesAreCompiled;
