//! # Tools::TauriSurface::Mime: the static MIME table row, parser and validator
//!
//! ## Contract
//!
//! - Schema index: declares the children `Extract`, `MIMERow`, `Parse`,
//!   `Validate`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: the static MIME table row, parser and validator.

pub mod Extract;

pub mod MIMERow;

pub mod Parse;

pub mod Validate;
