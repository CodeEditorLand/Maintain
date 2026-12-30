//! # DeriveImplementation::Implementation::Path::Maintain: the Maintain source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `MountainDTO`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Maintain/MountainDTO.rs"]
pub mod MountainDTO;
