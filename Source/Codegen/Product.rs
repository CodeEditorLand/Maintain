//! # Codegen::Product: the product document and the merge that fills it
//!
//! ## What this is
//!
//! The document as text and as parsed data, and the four passes that read
//! it: the reader that refuses a non-strict file, the `.env.Land*`
//! environment the merge resolves, the production question, and the merge
//! itself.
//!
//! ## Why it exists
//!
//! `Land/Element/Sky/Public/product.json` is the single source of truth for
//! the identity every Element reads at build time and at run time. The
//! generator overlays the `Product*` variables onto that document and writes
//! it back, so the document must keep the text it was read from: a write
//! that produced identical text must not touch the disk, and only the
//! original can prove that. The parsed value is kept beside the text because
//! a key this crate does not know must survive the round trip untouched.
//!
//! `Product` is a noun, so the value keeps the family name and each producer
//! takes a verb or its own subject: this file states the shape,
//! `Product::Merge` writes it back, and `Environment`, `Production` and `Read`
//! stand beside the merge because `Script` calls them without merging anything.
//!
//! ## What it refuses
//!
//! - A typed schema: the document is a generic value, so a field Land does not
//!   model is still written back.
//! - A lenient parse: the value is strict JSON, so a file with comments is
//!   reported as unreadable instead of being rewritten into a form its author
//!   never wrote.
//! - A collision: the value and the producers never share one file.

pub mod Environment;

pub mod Merge;

pub mod Production;

pub mod Read;

use std::path::PathBuf;

/// The product document as text and as parsed data.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The absolute path of the file.
	pub Path:PathBuf,

	/// The text the file held when it was read.
	pub Text:String,

	/// The parsed document, which a write replaces wholesale.
	pub Data:serde_json::Value,
}
