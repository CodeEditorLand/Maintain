//! # Derive::Relay::Record::Table: The extracted table and fallback sets.
//!
//! ## Contract
//!
//! - `Struct`: The extracted table and fallback sets.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record`; the parent module owns the shared
//!   contract.

/// The extracted table and fallback sets.
pub struct Struct {

	/// Every `MethodTable` row in declaration order.
	pub Entry:Vec<Entry::Struct>,

	/// The shapes whose unmapped `$method` calls use the `$scm:` prefix.
	pub ScmSurfaces:BTreeSet<String>,

	/// The stripped method names that fall back to `<Shape>.<name>`.
	pub Ambiguous:BTreeSet<String>,
}

#[path = "Table/Extractor.rs"]
pub mod Extractor;

#[path = "Table/Fn.rs"]
pub mod Fn;

#[path = "Table/ReadDeclaration.rs"]
pub mod ReadDeclaration;

#[path = "Table/ReadSet.rs"]
pub mod ReadSet;

#[path = "Table/ReadTable.rs"]
pub mod ReadTable;

use std::collections::BTreeSet;

use crate::Derive::Relay::Record::Entry;
