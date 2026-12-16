//! # Derive::IPC::Identity: one operation, one logical digest
//!
//! ## What this is
//!
//! The logical identity of an operation record: the existing domain-separated
//! SHA-256 kernel, sealed over the record's canonical bytes under the
//! `Knowledge` question at the current schema.
//!
//! ## Why it exists
//!
//! The record is stored under a key, and that key must be derived from the
//! record rather than from the file it was read from - otherwise moving the
//! checkout, or changing a branch without changing the bytes, would address a
//! different operation.
//!
//! ## What it refuses
//!
//! - A second hash: the seal is `Identity::Seal`, so there is one
//!   implementation and one set of published vectors.
//! - A path or revision: neither is an input here.
//! - A caller-chosen namespace: the domain is built from the question, the
//!   schema and the profile.

use crate::Identity::{Digest, Domain, Profile, Schema, Seal};
use super::Project::Operation::Operation;

/// The logical identity of one operation record.
pub fn Fn(Profile:Profile::Enum, Value:&Operation) -> Digest::Type {
	let Name = Domain::Name::Fn(
		Domain::Question::Enum::Knowledge,
		&Schema::Type::CURRENT,
		Profile,
	);

	Seal::Fn(Profile, &Name, Value)
}
