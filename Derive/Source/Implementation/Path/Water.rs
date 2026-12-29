//! # Derive::Implementation::Path::Water: the Water source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `RouteRecord`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Water/RouteRecord.rs"]
pub mod RouteRecord;
