//! # Derive::Command::Project: the registration records
//!
//! ## Contract
//!
//! - `Schema`: the record schema string `"Land.Command.Registration/0"`
//!   these values are written against.
//! - `Schema index`: declares `Contribution`, `Extraction` and
//!   `Registration`.
//! - Refuses a merged registration/contribution record: the two are distinct
//!   types (mechanism: type).
//! - Refuses a silent skip: unresolved calls are carried in
//!   `Extraction::Unresolved` (mechanism: `Extraction` field).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own the
//!   records.
//!
//! Schema index: `Project` declares the records.

pub mod Contribution;

pub mod Extraction;

pub mod Registration;

/// The record schema these values are written against.
pub const Schema:&str = "Land.Command.Registration/0";
