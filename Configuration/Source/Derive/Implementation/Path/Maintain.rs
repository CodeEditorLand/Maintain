//! # Derive::Implementation::Path::Maintain: the Maintain source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `ExchangeGeneration`, `GenerationRegistry`, `LedgerPath`, `MountainDTO`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod ExchangeGeneration;

pub mod GenerationRegistry;

pub mod LedgerPath;

pub mod MountainDTO;
