//! # Identity::Evidence: the readable values a digest was taken from
//!
//! ## What this is
//!
//! The source snapshot, the readable configuration and the lockfile path a
//! capture read, returned beside the record rather than discarded after the
//! seal.
//!
//! ## Why it exists
//!
//! A digest answers "which", and sometimes the answer is not enough: a reader
//! that wants to know which target triple or which rustflags produced a build
//! had to re-run the capture, and a later card that stores identities had
//! nothing to store but the hashes. Keeping the readable values makes the
//! record a summary and this the evidence behind it, so a fine-grained query
//! can read one field without re-deriving anything.
//!
//! ## What it refuses
//!
//! - A digest in place of the value: the point of the evidence is to be read,
//!   and a digest is not readable.
//! - An absent domain stated as a value: a snapshot or configuration that could
//!   not be read is `None`, which is a different fact from an empty struct.
//! - A guessed lockfile: the path is the one the inventory declared, so the
//!   evidence cannot name a file the capture did not hash - and an absent
//!   lockfile is `None`, which is a different fact from an empty path.
//! - A timestamp or a path to the checkout: neither is evidence of what was
//!   compiled.
//!
//! Implementation detail: the fields are the three reads `Capture` performs
//! before it seals anything.

use serde::{Deserialize, Serialize};

/// The readable values one capture was derived from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The working tree the revision digest was taken over, when it was read.
	pub Snapshot:Option<super::Snapshot::Struct>,

	/// The compilation parameters the configuration digest was taken over,
	/// when they were read.
	pub Configuration:Option<super::Configuration::Struct>,

	/// The lockfile path the dependency digest was taken over, or none when
	/// the inventory found no lockfile and the domain is `Unresolved`.
	pub Lock:Option<String>,
}
