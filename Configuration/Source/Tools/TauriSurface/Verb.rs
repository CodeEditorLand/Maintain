//! # Tools::TauriSurface::Verb: the `Maintain Tools TauriSurface` CLI operation enum
//!
//! ## Contract
//!
//! - Schema index: declares the children `Enum`; holds no definition of its
//!   own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: the `Maintain Tools TauriSurface` CLI operation enum.

pub mod Enum;
