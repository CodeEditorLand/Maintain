//! # Codegen::Output::Transport::Constants: the Transport manifest path, template and producer constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Producer`, `RustTarget`, `TsTarget`,
//!   `TemplateSource`, `Template` and `Header`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the Transport constants.

pub mod Header;

pub mod Producer;

pub mod RustTarget;

pub mod Template;

pub mod TemplateSource;

pub mod TsTarget;
