//! # Codegen::Sync::Vocabulary::Handler::Catalog: the handler registry document
//!
//! ## Contract
//!
//! - `Struct`: the registry document, in the order the Node script wrote it.

/// The registry document, in the order the Node script wrote it.
#[derive(Debug, Serialize)]
pub(super) struct Struct<'a> {

	/// The generator that wrote this file, so a reader knows its source
	/// without trusting a comment elsewhere.
	pub(super) Source:&'static str,

	/// The number of handler rows.
	pub(super) Total:usize,

	/// The handler rows in wire-name order.
	pub(super) Handlers:&'a [Record::Struct],
}

use serde::Serialize;

use crate::Derive::Handler::Project::Handler as Record;
