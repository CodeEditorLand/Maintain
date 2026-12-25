//! # Test::Codegen::DTOGenerator::TypeScript: TypeScript cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `MountainAliasesAreCompiled`,
//!   `NoHandBuiltTypeScriptText`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "TypeScript/MountainAliasesAreCompiled.rs"]
pub mod MountainAliasesAreCompiled;

#[path = "TypeScript/NoHandBuiltTypeScriptText.rs"]
pub mod NoHandBuiltTypeScriptText;
