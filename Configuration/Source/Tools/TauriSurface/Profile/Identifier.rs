//! # Tools::TauriSurface::Profile::Identifier: profile capability and permission identifier builders
//!
//! ## Contract
//!
//! - Schema index: declares the children `Capability`, `Permission`; holds no
//!   definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: profile capability and permission identifier builders.

pub mod Capability;

pub mod Permission;
