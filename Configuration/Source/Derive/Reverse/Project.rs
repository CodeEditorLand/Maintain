//! # Derive::Reverse::Project: the reverse route records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Policy` (the committed policy/fact record) and
//!   `Route` (one emitted route row and one committed fact row).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.
//!
//! Because: the extraction, the sender scan and the generator share one record
//! shape instead of restating the field names.

pub mod Policy;

pub mod Route;
