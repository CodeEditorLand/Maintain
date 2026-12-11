//! # Repository::Pin::Short: the seven-character commit a report prints
//!
//! ## What this is
//!
//! The short form of a commit ID, used by every `Pin` report line.
//!
//! ## Why it exists
//!
//! A full forty-character ID makes a report unreadable, and the same
//! seven-character form is used for both the old and the new side of a pin.
//! One definition keeps the two halves of a line the same width.
//!
//! ## What it refuses
//!
//! - Nothing: a `git2::Oid` always renders as forty hexadecimal characters,
//!   so the slice cannot be short.
//!
//! Implementation detail: `Fn` is the only function here.

/// The short form of a commit, for a report line.
pub fn Fn(Id:git2::Oid) -> String { Id.to_string()[..7].to_string() }
