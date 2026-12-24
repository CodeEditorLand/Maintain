//! # Derive::DTO::Manifest: the DTO manifest records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Allow`, `Classification`, `Family`, `Family_Manifest`, `Mapped`, `Outputs`, `Pending`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Allow;

pub mod Classification;

pub mod Family;

pub mod Family_Manifest;

pub mod Mapped;

pub mod Outputs;

pub mod Pending;
