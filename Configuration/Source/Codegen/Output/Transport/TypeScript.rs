//! # Codegen::Output::Transport::TypeScript: the TypeScript transport manifest renderer
//!
//! ## Contract
//!
//! - `Schema index`: declares the public `RenderTs` renderer and its private
//!   `Row` and `Value` helpers; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `TypeScript` declares the TypeScript manifest helpers and
//! renderer.

pub mod RenderTs;

mod Row;

mod Value;
