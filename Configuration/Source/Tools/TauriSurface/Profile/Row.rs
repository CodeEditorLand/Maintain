//! # Tools::TauriSurface::Profile::Row: profile projection, surface and manifest rows
//!
//! ## Contract
//!
//! - Schema index: declares the children `ProfileManifestRow`,
//!   `ProfileProjection`, `ProfileSurface`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: profile projection, surface and manifest rows.

pub mod ProfileManifestRow;

pub mod ProfileProjection;

pub mod ProfileSurface;
