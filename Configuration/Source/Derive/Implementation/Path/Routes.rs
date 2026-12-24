//! # Derive::Implementation::Path::Routes: the route table source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `VineRoute`, `WindChannel`, `WindRoute`, `WindSkyEvent`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod VineRoute;

pub mod WindChannel;

pub mod WindRoute;

pub mod WindSkyEvent;
