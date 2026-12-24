//! # Derive::Implementation::Path::Cocoon: the Cocoon source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `CocoonRoute`, `MainContext`, `Relay`, `ReversePolicy`, `ReverseRoutes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod CocoonRoute;

pub mod MainContext;

pub mod Relay;

pub mod ReversePolicy;

pub mod ReverseRoutes;
