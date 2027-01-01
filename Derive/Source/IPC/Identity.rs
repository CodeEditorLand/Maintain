//! # Derive::IPC::Identity: one operation, one logical digest
//!
//! ## Contract
//!
//! - `Fn(Profile, Value) -> Digest::Type`: seals `Value`'s canonical bytes
//!   under the `Knowledge` question at `Schema::IdentitySchema::Current` and
//!   the given profile, using `Identity::Seal::Fn`.
//! - `MUST` derive the domain from the question, schema and profile; no
//!   caller-chosen namespace and no path or revision enters the digest
//!   (mechanism: `Domain::Name::Fn` and `Value` fields).
//! - `MUST` use the one existing `Identity::Seal` implementation rather than a
//!   second hash (mechanism: call to `Seal::Fn`).
//!
//! ## Limits
//!
//! - Does not include the source path or revision; those are not fields of
//!   `Operation`.
//! - Does not define the canonical bytes; `Identity::Canonical::Value` on
//!   `Operation` owns that.

/// The logical identity of one operation record.
pub fn Fn(
	Profile: Profile::IdentityProfile,

	Value: &Operation,
) -> Digest::IdentityDigest {
	let Name = Domain::Name::Fn(
		Domain::Question::DomainQuestion::Knowledge,
		&Schema::IdentitySchema::Current,
		Profile,
	);

	Seal::Fn(Profile, &Name, Value)
}

use Identity::{Digest, Domain, Profile, Schema, Seal};

use crate::IPC::Project::Operation::ProjectOperationRow as Operation;
