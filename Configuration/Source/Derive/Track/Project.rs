//! # Derive::Track::Project: the selection records
//!
//! ## What this is
//!
//! One record per domain: its name, its position in the dispatcher, the
//! predicate forms it claims, and the operations its handler implements.
//!
//! ## Why it exists
//!
//! The three lists are the algebra the dispatcher actually runs. Keeping them
//! as one record per domain means a discrepancy is a property of the record,
//! not a fact someone has to reconstruct by reading two files side by side.
//!
//! ## What it refuses
//!
//! - A merged list: claimed and implemented stay separate, because their
//!   disagreement is the finding.
//! - A path: the record names the domain, not the file it was read from.
//!
//! Schema index: `Project` declares the record's parts.

pub mod Domain;

pub mod Predicate;

pub mod Selection;

/// The record schema these values are written against.
pub const SCHEMA:&str = "Land.Track.Selection/0";
