//! # Knowledge::Identity: one record, one logical digest
//!
//! ## What this is
//!
//! The logical identity of a knowledge record: the existing domain-separated
//! SHA-256 kernel, sealed over the record's canonical bytes under the
//! `Knowledge` question at the current schema.
//!
//! ## Why it exists
//!
//! Two databases can hold the same records in different insertion orders and
//! occupy different pages. The identity that addresses a record must therefore
//! be derived from the record, not from the file - otherwise a rebuild that
//! changed nothing but its order would invalidate every consumer.
//!
//! ## What it refuses
//!
//! - A second hash: the seal is `Identity::Seal`, so there is one
//!   implementation and one set of published vectors.
//! - A caller-chosen namespace: the domain is built from the question, the
//!   schema and the profile, so a typo cannot create one.
//! - A physical identity: page layout, file bytes and timestamps are not inputs
//!   here.

use crate::Identity::{Digest, Domain, Profile, Schema, Seal};
use super::Record::{Metadata, Receipt};

/// The logical identity of one metadata record.
pub fn Fn(Profile:Profile::Enum, Value:&Metadata::Type) -> Digest::Type {
	let Name = Domain::Name::Fn(
		Domain::Question::Enum::Knowledge,
		&Schema::Type::CURRENT,
		Profile,
	);

	Seal::Fn(Profile, &Name, Value)
}

/// The logical identity of one receipt record.
pub fn Receipt(Profile:Profile::Enum, Value:&Receipt::Type) -> Digest::Type {
	let Name = Domain::Name::Fn(
		Domain::Question::Enum::Knowledge,
		&Schema::Type::CURRENT,
		Profile,
	);

	Seal::Fn(Profile, &Name, Value)
}
