//! # Tools::TauriSurface::Profile::Projection: profile projection derivation from resolved features and commands
//!
//! ## Contract
//!
//! - Schema index: declares the children `For`, `Project`; holds no definition
//!   of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: profile projection derivation from resolved features and commands.

pub mod For;

pub mod Project;
