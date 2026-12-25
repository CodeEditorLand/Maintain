//! # Build::Contract::Fact: read a fact table from the store or Rest's generated tree
//!
//! ## Contract
//!
//! - `Read<T>(Store, Name, From_Store)`: when `Store` (`Knowledge.redb`)
//!   exists, reads the rows through `From_Store` (the store reader); when the
//!   store file is absent, reads
//!   `<LandRoot>/Element/Rest/Generated/Fact/<Name>.json` (written by Rest's
//!   `Server::Fact` via `FactTable::Tree`, R17) into `Vec<T>`.
//! - `MUST` return an empty row set when the generated file is missing.
//! - The Land root is derived from the store path (`Target/Knowledge.redb` ->
//!   `..` -> `..`), so callers pass only the store path.
//!
//! ## Limits
//!
//! - A malformed generated file is an error naming the table; it is never
//!   silently read as empty.
//! - `Workaround` rows have no generated table; they read as empty without the
//!   store (their defaults are empty).

pub mod Legacy;

pub mod Read;
