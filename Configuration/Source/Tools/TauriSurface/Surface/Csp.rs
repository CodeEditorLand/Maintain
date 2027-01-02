//! # Tools::TauriSurface::Surface::Csp: CSP directive/value pair projection
//!
//! ## Contract
//!
//! - Schema index: declares the children `Pairs`; holds no definition of its
//!   own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: CSP directive/value pair projection.

pub mod Pairs;
