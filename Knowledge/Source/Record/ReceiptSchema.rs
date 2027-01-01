//! # Knowledge::Record::ReceiptSchema: the receipt record schema name
//!
//! ## Contract
//!
//! - `Const:&str`: the schema name `"Land.Knowledge.Receipt/0"` for receipt
//!   records.
//!
//! ## Limits
//!
//! - A constant; `Codegen::Engine::Contract` writes it.

/// The schema every receipt record is written against.
pub const Const: &str = "Land.Knowledge.Receipt/0";
