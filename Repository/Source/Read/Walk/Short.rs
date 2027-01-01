//! # Repository::Read::Walk::Short: the seven-character commit a report prints
//!
//! ## Contract
//!
//! - `Fn(ID:git2::Oid) -> String`: return the first seven hexadecimal
//!   characters of `ID`.
//! - `MUST` return exactly seven characters (mechanism: `git2::Oid` renders as
//!   forty hexadecimal characters).
//!
//! ## Limits
//!
//! - Does not accept a string or a shorter id; the parameter is a `git2::Oid`.
//! - Does not resolve an abbreviated id; it only slices a full one.
//!
//! Because: `Pin` and `Save` each carried a private copy and `Reset` sliced
//! the string inline, so one definition keeps every report at the same width.

/// The short form of a commit, for a report line.
pub fn Fn(ID: git2::Oid) -> String { ID.to_string()[..7].to_string() }
