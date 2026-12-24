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

pub mod Artefact;

pub mod Clock;

pub mod Metadata;

pub mod Receipt;

pub mod ReceiptSchema;

pub mod Reconciliation;

pub mod Schema;
