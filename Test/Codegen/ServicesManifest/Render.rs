//! # Test::Codegen::ServicesManifest::Render: Render cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Render_Produces_Module`,
//!   `TypeScript_Module_Renders_Typed_Declarations`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Render/Render_Produces_Module.rs"]
pub mod Render_Produces_Module;

#[path = "Render/TypeScript_Module_Renders_Typed_Declarations.rs"]
pub mod TypeScript_Module_Renders_Typed_Declarations;
