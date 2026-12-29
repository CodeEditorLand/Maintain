//! # Codegen::Engine: the shared emit record, output lines and TypeScript table template
//!
//! ## Contract
//!
//! - `Schema index`: declares the shared codegen children `Emit`, `Show` and
//!   `Table`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: the generators share one write effect and one template validator,
//! so the support lives in one category.
//!
//! Schema index: `Engine` declares the shared codegen support modules.

pub mod Emit;

pub mod Show;

pub mod Table;
