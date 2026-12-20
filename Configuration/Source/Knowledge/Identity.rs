//! # Knowledge::Identity: one record, one logical digest
//!
//! ## Contract
//!
//! - `Fn(Profile, &Metadata::Type) -> Digest::Type`: logical identity of one
//!   metadata record.
//! - `Receipt(Profile, &Receipt::Type) -> Digest::Type`: logical identity of
//!   one receipt record.
//! - `MUST` derive the domain from `Domain::Name` under the `Knowledge`
//!   question, `Schema::Type::Current` and the supplied profile, and seal
//!   through `Identity::Seal`.
//! - `MUST NOT` use page layout, file bytes or timestamps as inputs.
//!
//! ## Limits
//!
//! - Does not validate record contents beyond what `Seal::Fn` canonicalises.
//! - Both functions share the same question and schema; the record shape
//!   distinguishes them.
//!
//! Cohesive mechanism: `Fn` and `Receipt` share one domain/seal path for two
//! record types.

use crate::Identity::{Digest, Domain, Profile, Schema, Seal};

use super::Record::{Metadata, Receipt};

/// The logical identity of one metadata record.
pub fn Fn(Profile:Profile::Enum, Value:&Metadata::Type) -> Digest::Type {

	let Name = Domain::Name::Fn(
		Domain::Question::Enum::Knowledge,

		&Schema::Type::Current,

		Profile,
	);

	Seal::Fn(Profile, &Name, Value)
}

/// The logical identity of one receipt record.
pub fn Receipt(Profile:Profile::Enum, Value:&Receipt::Type) -> Digest::Type {

	let Name = Domain::Name::Fn(
		Domain::Question::Enum::Knowledge,

		&Schema::Type::Current,

		Profile,
	);

	Seal::Fn(Profile, &Name, Value)
}
