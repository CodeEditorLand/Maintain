//! # Knowledge::Identity::Fn: the logical identity of one metadata record
//!
//! ## Contract
//!
//! - `Fn(Profile, &Metadata::Type) -> Digest::Type`: logical identity of one
//!   metadata record.
//! - `MUST` derive the domain from `Domain::Name` under the `Knowledge`
//!   question, `Schema::Type::Current` and the supplied profile, and seal
//!   through `Identity::Seal`.
//!
//! ## Limits
//!
//! - Does not validate record contents beyond what `Seal::Fn` canonicalises.

/// The logical identity of one metadata record.
pub fn Fn(Profile:Profile::Enum, Value:&Metadata::Type) -> Digest::Type {

	let Name = Domain::Name::Fn(
		Domain::Question::Enum::Knowledge,

		&Schema::Type::Current,

		Profile,
	);

	Seal::Fn(Profile, &Name, Value)
}

use Identity::{Digest, Domain, Profile, Schema, Seal};

use crate::Knowledge::Record::Metadata;
