//! # Knowledge::Identity: one record, one logical digest
//!
//! ## Contract
//!
//! - `Fn::Fn(Profile, &Metadata::RecordMetadata) -> Digest::IdentityDigest`: logical identity of
//!   one metadata record.
//! - `Receipt::Fn(Profile, &Receipt::RecordReceipt) -> Digest::IdentityDigest`: logical identity
//!   of one receipt record.
//! - `MUST` derive the domain from `Domain::Name` under the `Knowledge`
//!   question, `Schema::IdentitySchema::Current` and the supplied profile, and seal
//!   through `Identity::Seal`.
//! - `MUST NOT` use page layout, file bytes or timestamps as inputs.
//!
//! ## Limits
//!
//! - Does not validate record contents beyond what `Seal::Fn` canonicalises.
//! - Both functions share the same question and schema; the record shape
//!   distinguishes them.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Identity/Fn.rs"]
pub mod Fn;

#[path = "Identity/Receipt.rs"]
pub mod Receipt;
