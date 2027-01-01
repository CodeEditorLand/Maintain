//! # Knowledge::Identity::Receipt: the logical identity of one receipt record
//!
//! ## Contract
//!
//! - `Fn(Profile, &Receipt::RecordReceipt) -> Digest::IdentityDigest`: logical
//!   identity of one receipt record.
//! - `MUST` derive the domain from `Domain::Name` under the `Knowledge`
//!   question, `Schema::IdentitySchema::Current` and the supplied profile, and
//!   seal through `Identity::Seal`.
//!
//! ## Limits
//!
//! - Does not validate record contents beyond what `Seal::Fn` canonicalises.

/// The logical identity of one receipt record.
pub fn Fn(
	Profile: Profile::IdentityProfile,

	Value: &Receipt::RecordReceipt,
) -> Digest::IdentityDigest {
	let Name = Domain::Name::Fn(
		Domain::Question::DomainQuestion::Knowledge,
		&Schema::IdentitySchema::Current,
		Profile,
	);

	Seal::Fn(Profile, &Name, Value)
}

use Identity::{Digest, Domain, Profile, Schema, Seal};

use crate::Record::Receipt;
