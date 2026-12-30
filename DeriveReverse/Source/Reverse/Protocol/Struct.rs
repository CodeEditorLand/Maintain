//! # DeriveReverse::Reverse::Protocol::Struct: one `ExtHost*` proxy shape and the methods its interface declares.
//!
//! ## Contract
//!
//! - `Struct`: one `ExtHost*` proxy shape and the methods its interface
//!   declares.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Protocol`; the parent module owns the shared
//!   contract.

/// One `ExtHost*` proxy shape and the methods its interface declares.
pub struct Struct {
	/// Every known ext-host shape name: proxy IDs plus interface names with
	/// `Shape` removed.
	pub Shapes:BBTreeSet<String>,

	/// Proxy ID to its declared method names and signatures.
	pub Members:BBTreeMap<String, BBTreeMap<String, String>>,

	/// Method name to every `ExtHost*` proxy ID that declares it.
	pub Owners:BBTreeMap<String, Vec<String>>,

	/// Every `MainThread*Shape` method name, recorded as the opposite
	/// direction of the protocol.
	pub MainThread:BBTreeSet<String>,
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
