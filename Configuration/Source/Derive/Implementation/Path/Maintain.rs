//! # Derive::Implementation::Path::Maintain: the Maintain source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `GenerationRegistry` and `MountainDTO`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Maintain/GenerationRegistry.rs"]
pub mod GenerationRegistry;

#[path = "Maintain/MountainDTO.rs"]
pub mod MountainDTO;
