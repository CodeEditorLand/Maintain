//! # CodegenContract::Generator::DTO::TypeScript: map DTO shapes and items to typed model rows
//!
//! ## Contract
//!
//! - `Schema index`: declares `Shape`, `Member` and `Decl`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `TypeScript` declares the DTO model mapping helpers.

pub mod Decl;

mod Member;

mod Shape;
