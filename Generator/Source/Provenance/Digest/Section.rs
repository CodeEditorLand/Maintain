//! # Provenance::Digest::Section: canonical section bytes, derived-row codecs and section digest resolution
//!
//! ## Contract
//!
//! - `Bytes::Fn` is the one canonical bytes encoder for `Target/Knowledge.redb#<Section>` selectors; `Digest::Fn` hashes those bytes.
//! - `Read_Stage::Fn` and `Restore_Stage::Fn` read and restore recorded section outputs; `Derived_Path::Fn` and `Open_Derived_Snapshot::Fn` classify and open derived snapshots.
//! - `Encode_Derived_Row::Fn` / `Decode_Derived_Rows::Fn` are the canonical derived-row text codec; `Family_Table::Fn` and `JSON_Rows::Fn` encode typed Store family tables.
//!
//! ## Limits
//!
//! - Section selectors without a stable owning reader stay local-verified.

pub mod Bytes;

pub mod Decode_Derived_Rows;

pub mod Derived_Path;

pub mod Digest;

pub mod Encode_Derived_Row;

pub mod Family_Table;

pub mod JSON_Rows;

pub mod Open_Derived_Snapshot;

pub mod Read_Stage;

pub mod Restore_Stage;
