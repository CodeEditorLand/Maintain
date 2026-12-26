//! # Codegen::Sync::Vocabulary::Discard::Catalog: the discard vocabulary document
//!
//! ## Contract
//!
//! - `Struct`: the vocabulary document, in the order the Node script wrote it.

/// The vocabulary document, in the order the Node script wrote it.
#[derive(Debug, Serialize)]
pub(super) struct Struct<'a> {

	/// The generator that wrote this file, so a reader knows its source
	/// without trusting a comment elsewhere.
	pub(super) Source:&'static str,

	/// The number of acknowledgement rows.
	pub(super) Total:usize,

	/// The acknowledgement rows in (Reason, File) order.
	pub(super) Reasons:&'a [Record::Struct],
}

use serde::Serialize;

use crate::Derive::Discard::Project::Record;
