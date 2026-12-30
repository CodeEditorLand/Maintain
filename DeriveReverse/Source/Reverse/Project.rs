//! # DeriveReverse::Reverse::Project: the reverse route records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Derived` (the reverse derivation outcome),
//!   `Policy` (the authored policy record), `Protocol` (the selected ExtHost
//!   protocol projection) and `Route` (one emitted route row and one derived
//!   fact row).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.
//!
//! Because: the extraction, the sender scan and the generator share one record
//! shape instead of restating the field names.

#[path = "Project/Derived.rs"]
pub mod Derived;

#[path = "Project/Policy.rs"]
pub mod Policy;

#[path = "Project/Protocol.rs"]
pub mod Protocol;

#[path = "Project/Route.rs"]
pub mod Route;
