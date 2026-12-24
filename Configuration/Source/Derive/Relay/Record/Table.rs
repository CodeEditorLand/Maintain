//! # Derive::Relay::Record::Table: The extracted table and fallback sets.
//!
//! ## Contract
//!
//! - `Struct`: The extracted table and fallback sets.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record`; the parent module owns the shared contract.

use std::collections::BTreeSet;


use crate::Derive::Relay::Record::Entry;

/// The extracted table and fallback sets.
pub struct Struct {
	/// Every `MethodTable` row in declaration order.
	pub Entry:Vec<Entry::Struct>,

	/// The shapes whose unmapped `$method` calls use the `$scm:` prefix.
	pub ScmSurfaces:BTreeSet<String>,

	/// The stripped method names that fall back to `<Shape>.<name>`.
	pub Ambiguous:BTreeSet<String>,
}

pub mod Extractor;

pub mod Fn;

pub mod ReadDeclaration;

pub mod ReadSet;

pub mod ReadTable;
