//! # Knowledge::Record::Artefact: what an Element actually produced
//!
//! ## What this is
//!
//! One record per artefact an Element publishes: its own name, the kind, the
//! tree-relative address, the digest of the bytes at that address, the variant
//! it belongs to, and the round that wrote it.
//!
//! ## Why it exists
//!
//! An Element that reads a sibling's `Target/` is reading a directory by
//! convention. A record is an address: the producer names what it made, the
//! digest proves the bytes are the ones it made, and a consumer asks for the
//! address instead of guessing a path.
//!
//! ## What it refuses
//!
//! - A record without a digest: an artefact whose bytes cannot be checked is a
//!   claim about a directory, not about what shipped.
//! - A record whose address is absent: publishing a path nothing produced is
//!   how a phantom mapping enters the build.

use serde::{Deserialize, Serialize};

use crate::Identity::Canonical;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Artefact/0";

/// One artefact, as its producer declared it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Schema:String,

	/// The Element that produced it, e.g. `Rest`.
	pub Element:String,

	/// What it is: `Tree`, `Pages`, `File`, `Sidecar`.
	pub Kind:String,

	/// The tree-relative address, e.g. `Element/Rest/Target/Microsoft/VSCode`.
	pub At:String,

	/// The digest of everything under `At`, so a consumer can refuse stale
	/// bytes.
	pub Digest:String,

	/// Which product it belongs to, or empty when it belongs to all of them.
	pub Variant:String,

	/// The round that published it.
	pub Round:u64,
}

impl Type {
	/// The store key: one artefact per element and kind.
	pub fn Key(&self) -> String { format!("{}/{}", self.Element, self.Kind) }
}

impl Canonical::sealed::Sealed for Type {}

impl Canonical::Value for Type {}
