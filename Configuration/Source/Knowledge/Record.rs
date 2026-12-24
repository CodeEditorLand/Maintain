//! # Knowledge::Record: the record families the tables store
//!
//! ## Contract
//!
//! - `Schema::Const`: the schema name `"Land.Knowledge.Metadata/0"` for metadata
//!   records.
//! - `ReceiptSchema::Const`: the schema name `"Land.Knowledge.Receipt/0"` for
//!   receipt records.
//! - `MUST` declare each record family as a struct with a fixed declaration
//!   order, because its canonical bytes are its identity.
//! - Refuses a map-shaped record: key order would become part of the identity
//!   (mechanism: struct declaration order and `Canonical::Value`).
//!
//! ## Limits
//!
//! - Only strings, integers and nested records can be canonicalised; a field
//!   this context cannot canonicalise is not supported.
//!
//! Because: a digest over an unordered map would move when the serializer
//! changed rather than when the record did.
//!
//! Schema index: `Record` declares the families and its two schema constants.

#[path = "Record/Artefact.rs"]
pub mod Artefact;

#[path = "Record/Clock.rs"]
pub mod Clock;

#[path = "Record/Metadata.rs"]
pub mod Metadata;

#[path = "Record/Receipt.rs"]
pub mod Receipt;

#[path = "Record/ReceiptSchema.rs"]
pub mod ReceiptSchema;

#[path = "Record/Reconciliation.rs"]
pub mod Reconciliation;

#[path = "Record/Schema.rs"]
pub mod Schema;
