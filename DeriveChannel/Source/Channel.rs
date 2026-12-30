//! # DeriveChannel::Channel: the wire name behind an event variant
//!
//! ## Contract
//!
//! - `Schema index`: declares `Extract` (the table reader, call-site reader and
//!   route-metadata reader) and `Project` (the record declarations).
//! - `MUST` the event table be the single authority for the variant-to-wire
//!   map: `Extract` reads the macro invocation and `Closure` joins call sites
//!   to the wire names it states.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Extract` owns the parse and
//!   `Project` owns the records.
//!
//! Schema index: `Channel` declares the extraction and its record.

#[path = "Channel/Extract.rs"]
pub mod Extract;

#[path = "Channel/Project.rs"]
pub mod Project;

#[path = "Channel/Route.rs"]
pub mod Route;
