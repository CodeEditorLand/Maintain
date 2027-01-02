//! # Tools::TauriSurface::Command::Parse: `generate_handler!` parsing and its identifier/attribute helpers
//!
//! ## Contract
//!
//! - Schema index: declares the children `Attribute`, `Fallback`, `Handler`,
//!   `Identifier`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: `generate_handler!` parsing and its identifier/attribute helpers.

pub mod Attribute;

pub mod Fallback;

pub mod Handler;

pub mod Identifier;
