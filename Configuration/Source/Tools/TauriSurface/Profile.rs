//! # Tools::TauriSurface::Profile: the per-profile Tauri security projections and their deduplicated surfaces
//!
//! ## Contract
//!
//! - Schema index: declares the children `Identifier`, `Projection`, `Render`,
//!   `Resolve`, `Row`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: the per-profile Tauri security projections and their deduplicated
//! surfaces.

pub mod Identifier;

pub mod Projection;

pub mod Render;

pub mod Resolve;

pub mod Row;
