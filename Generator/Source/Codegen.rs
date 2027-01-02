//! # Codegen: the shared generator support modules
//!
//! ## Contract
//!
//! - `Schema index:` declares the support categories `Engine`, `Output` and
//!   `SemanticTokenLegend`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Codegen` declares the generator-support codegen context.

pub mod Engine;

pub mod Output;

pub mod SemanticTokenLegend;
