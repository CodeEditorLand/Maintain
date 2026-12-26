//! # Derive::Implementation::Surface: the implementation surface file scans
//!
//! ## Contract
//!
//! - `Schema index`: declares `ManualTile`, `Mark`, `Roots`, `SurfaceFiles`,
//!   `Walk`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Surface/ManualTile.rs"]
pub mod ManualTile;

#[path = "Surface/Mark.rs"]
pub mod Mark;

#[path = "Surface/Roots.rs"]
pub mod Roots;

#[path = "Surface/SurfaceFiles.rs"]
pub mod SurfaceFiles;

#[path = "Surface/Walk.rs"]
pub mod Walk;
