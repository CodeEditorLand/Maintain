//! # Derive::Transport::Extract::Source: the file read and constant-table helpers behind the transport extraction.
//!
//! ## Contract
//!
//! - `Read`: read one file relative to the Land root.
//! - `Table`: read a `const <Name>: &[Struct]` table into named string cells.
//! - `Pairs`: read a `const <Name>: &[(&str, &str)]` table into string pairs.
//! - `Cell`: the value of one named string cell, or an empty string.
//!
//! ## Limits
//!
//! - Reads only the named constants and arrays; a differently named table is
//!   refused, never guessed.
//!
//! Because: the generated Rust tables share one reader for their string cells
//! and pairs.

pub mod Cell;

pub mod Pairs;

pub mod Read;

pub mod Table;
