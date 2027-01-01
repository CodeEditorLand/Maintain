//! # Knowledge::Record::Schema: the metadata record schema name
//!
//! ## Contract
//!
//! - `Const:&str`: the schema name `"Land.Knowledge.Metadata/0"` for metadata
//!   records.
//!
//! ## Limits
//!
//! - A constant; `Export::Fn` and `Codegen::Engine::Contract` write it.

/// The schema every metadata record is written against.
pub const Const: &str = "Land.Knowledge.Metadata/0";
