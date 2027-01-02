//! # Tools::TauriSurface::Profile::Resolve: profile feature resolution and surface deduplication
//!
//! ## Contract
//!
//! - Schema index: declares the children `Features`, `Surfaces`; holds no
//!   definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: profile feature resolution and surface deduplication.

pub mod Features;

pub mod Surfaces;
