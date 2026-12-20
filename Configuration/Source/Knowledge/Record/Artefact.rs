//! # Knowledge::Record::Artefact: what an Element actually produced
//!
//! ## Contract
//!
//! - `Type`: one record per artefact an Element publishes: element, kind,
//!   tree-relative address, digest, variant and round.
//! - `Type::Key(&self) -> String`: the store key `Element/Kind`.
//! - `MUST` carry the digest of the bytes at `At`, so a consumer can detect
//!   stale bytes.
//! - `MUST` carry the tree-relative address in `At`.
//!
//! ## Limits
//!
//! - Does not reject an empty `Digest` or `At`; emptiness is not validated
//!   here.
//! - Does not check that the bytes under `At` still match `Digest`.
//!
//! Because: an address plus a digest lets a consumer ask for what shipped
//! instead of guessing a directory path.

use serde::{Deserialize, Serialize};

use crate::Identity::Canonical;

/// The record schema this module writes.
pub const Schema:&str = "Land.Knowledge.Artefact/0";

/// One artefact, as its producer declared it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {

	/// The record schema this module writes.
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
