//! # Tools::TauriSurface::Constant::Fact: the `Upstream.TauriConfig` knowledge fact paths
//!
//! ## Contract
//!
//! - Schema index: declares the children `TauriConfigFact`,
//!   `TauriConfigFactSection`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: the `Upstream.TauriConfig` knowledge fact paths.

pub mod TauriConfigFact;

pub mod TauriConfigFactSection;
