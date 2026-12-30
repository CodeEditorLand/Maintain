//! # DeriveDTO::DTO::Manifest: the DTO manifest records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Allow`, `Classification`, `Family`,
//!   `Family_Manifest`, `Mapped`, `Outputs`, `Pending`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Manifest/Allow.rs"]
pub mod Allow;

#[path = "Manifest/Classification.rs"]
pub mod Classification;

#[path = "Manifest/Family.rs"]
pub mod Family;

#[path = "Manifest/Family_Manifest.rs"]
pub mod Family_Manifest;

#[path = "Manifest/Mapped.rs"]
pub mod Mapped;

#[path = "Manifest/Outputs.rs"]
pub mod Outputs;

#[path = "Manifest/Pending.rs"]
pub mod Pending;
