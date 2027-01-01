//! # DeriveTrack::Track::Project: the selection records
//!
//! ## Contract
//!
//! - `Schema`: the record schema string `"Land.Track.Selection/0"` these values
//!   are written against.
//! - `Schema index`: declares `Domain`, `Predicate` and `Selection`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the records.
//! - Claimed and implemented operations stay separate; their disagreement is
//!   the finding, not an error to merge.
//! - A record names the domain, not the file it was read from.
//!
//! Because: the three lists are the algebra the dispatcher actually runs, so
//! one record per domain makes a discrepancy a property of the record.
//!
//! Schema index: `Project` declares the record's parts.

#[path = "Project/Domain.rs"]
pub mod Domain;

#[path = "Project/Predicate.rs"]
pub mod Predicate;

#[path = "Project/Selection.rs"]
pub mod Selection;

/// The record schema these values are written against.
pub const Schema: &str = "Land.Track.Selection/0";
