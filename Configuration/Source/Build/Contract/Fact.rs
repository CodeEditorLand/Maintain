//! # Build::Contract::Fact: read a typed fact table from the shared store
//!
//! ## Contract
//!
//! - `Read<T>(Store, Name, From_Store)`: reads the rows through `From_Store`
//!   (the typed `Store` family reader) from `Knowledge.redb`. There is no
//!   generated JSON table fallback: the scanned Rest facts live only as typed
//!   redb rows written by `Rest Inspect Fact`.
//! - Refuses the store reader's error with the table name in the message
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A missing store is an error from the reader; callers that choose a default
//!   collapse it to an empty row set themselves (`|> Default`).
//! - `Legacy` still selects the optional legacy store path for the other
//!   build-transaction readers; fact reads no longer depend on it.

pub mod Legacy;

pub mod Read;
