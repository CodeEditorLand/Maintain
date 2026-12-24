//! # Test::Knowledge::Reconcile::Config: Config cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Artifact`, `Body`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Config/Artifact.rs"]
pub mod Artifact;

#[path = "Config/Body.rs"]
pub mod Body;
