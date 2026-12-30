//! # DeriveTransport::Transport::Extract::Source: the file read and constant-table helpers behind the transport extraction.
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

#[path = "Source/Cell.rs"]
pub mod Cell;

#[path = "Source/Pairs.rs"]
pub mod Pairs;

#[path = "Source/Read.rs"]
pub mod Read;

#[path = "Source/Table.rs"]
pub mod Table;
