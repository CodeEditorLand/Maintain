
//! # Codegen::Route: one method a routing tier knows how to handle
//!
//! ## What this is
//!
//! One name, the file it was found in, and the tier that owns it.
//!
//! ## Why it exists
//!
//! The route manifest is three sets of names, and every name came from one
//! file in one tier. Holding the name, the file and the tier together means
//! the generator can deduplicate by name while still reporting where the
//! name was found, and the three sets are a grouping of one list rather than
//! three independent scans.
//!
//! ## What it refuses
//!
//! - A fourth tier: the manifest has three tiers, and tier four is the
//!   absence of all three.
//! - A path spelling: the path is relative to the Land root and is recorded
//!   as the scan found it.
//! - Behaviour: this file states one route, never how the manifest is built.

/// One method a routing tier knows how to handle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The method or export name the router matches.
	pub Name:String,

	/// The file the name was found in, relative to the Land root.
	pub Path:String,

	/// The tier that owns it: `Mountain`, `StockLift` or `Cocoon`.
	pub Component:String,
}
