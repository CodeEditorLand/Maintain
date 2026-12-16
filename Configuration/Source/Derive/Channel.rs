//! # Derive::Channel: the wire name behind an event variant
//!
//! ## What this is
//!
//! Reads the event table that expands into `SkyEvent::Enum`: one variant, one
//! wire string, in declaration order.
//!
//! ## Why it exists
//!
//! Mountain emits `SkyEvent::Enum::InputBoxShow.AsStr()`, not a literal, and
//! Sky listens for the string that expansion produces. A scanner that reads
//! only literals sees neither side of the bindback. The table is the single
//! authority for both, and reading it makes the channel derivable rather than
//! guessed.
//!
//! ## What it refuses
//!
//! - A variant without a wire string: the macro's own grammar requires one, so
//!   a table that does not parse is an error, not an empty map.
//! - A second naming authority: the record states the table, not a copy of it.
//!
//! Schema index: `Channel` declares the extraction and its record.

pub mod Extract;

pub mod Project;
