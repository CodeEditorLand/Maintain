//! # Knowledge::Record: the record families the tables store
//!
//! ## What this is
//!
//! One module per record family. A family is a struct with a declaration
//! order, because its canonical bytes are its identity.
//!
//! ## Why it exists
//!
//! A record that is a map, a tuple or a builder has no canonical order, and a
//! digest over it would move when the serializer changed rather than when the
//! record did. Naming each family as a struct is what makes the bytes a
//! function of the schema.
//!
//! ## What it refuses
//!
//! - A record that is a map: key order would become part of the identity.
//! - A record that is only a table row: the struct is the schema, the table is
//!   where it is stored.
//! - A field this context cannot canonicalise: strings, integers and nested
//!   records only.
//!
//! Schema index: `Record` declares the families.

/// The schema every metadata record is written against.
pub const SCHEMA:&str = "Land.Knowledge.Metadata/0";

/// The schema every receipt record is written against.
pub const RECEIPT_SCHEMA:&str = "Land.Knowledge.Receipt/0";

pub mod Metadata;

pub mod Receipt;

pub mod Reconciliation;

pub mod Service;

pub mod Clock;

pub mod Artefact;

pub mod Claim;
