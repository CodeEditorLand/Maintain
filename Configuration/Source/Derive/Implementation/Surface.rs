//! # Derive::Implementation::Surface: the implementation surface file scans
//!
//! ## Contract
//!
//! - `Schema index`: declares `ManualTile`, `Mark`, `SurfaceFiles`, `Walk`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod ManualTile;

pub mod Mark;

pub mod SurfaceFiles;

pub mod Walk;
