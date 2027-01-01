//! # Derive::Relay::Source::MainContext: The generated MainThreadProtocol method index.
//!
//! ## Contract
//!
//! - `SourceMainContext`: The generated MainThreadProtocol method index.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source`; the parent module owns the shared
//!   contract.

/// The generated MainThreadProtocol method index.
#[derive(Clone)]
pub struct SourceMainContext {
	/// Each generated shape that declares `$` methods and its declared `$`
	/// methods.
	pub Shapes: BBTreeMap<String, BBTreeSet<String>>,

	/// The number of non-legacy `MainThreadMethodTable` rows read.
	pub Methods: usize,
}

#[path = "MainContext/Fn.rs"]
pub mod Fn;

// Canonical DeriveSourceMainContext Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	SourceMainContextKind,
	"DeriveSourceMainContext",
	SourceMainContext,
	Columns = ["Shapes", "Methods"]
);

/// Canonical Container row for one SourceMainContext.
pub type SourceMainContextContainer = Carrier::Row<SourceMainContextKind>;

impl SourceMainContext {
	/// Wraps this SourceMainContext row as one canonical Container row.
	pub fn As_Container(&self) -> SourceMainContextContainer {
		SourceMainContextContainer::From_Body(
			format!("DeriveSourceMainContext:{}", self.Methods),
			self.clone(),
		)
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
