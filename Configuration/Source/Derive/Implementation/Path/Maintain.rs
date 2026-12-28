//! # Derive::Implementation::Path::Maintain: the Maintain source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `ExchangeGeneration`, `GenerationRegistry`,
//!   `MountainDTO`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Maintain/ExchangeGeneration.rs"]
pub mod ExchangeGeneration;

#[path = "Maintain/GenerationRegistry.rs"]
pub mod GenerationRegistry;

#[path = "Maintain/MountainDTO.rs"]
pub mod MountainDTO;
