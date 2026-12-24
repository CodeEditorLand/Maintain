//! # Oracle::Record::Evidence: a declaration's position in a pinned source
//!
//! ## Contract
//!
//! - `Struct`: a declaration's position in a pinned source, and the digest of
//!   its bytes.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Record`; the parent module owns the shared contract.

use serde::Serialize;

/// A declaration's position in a pinned source, and the digest of its bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Struct {
	/// The source revision the bytes belong to.
	pub Revision:String,

	/// The source path, relative to the source origin.
	pub Path:String,

	/// SHA-256 of the whole source file.
	pub SourceSha256:String,

	/// Start byte offset of the declaration span.
	pub StartByte:u32,

	/// End byte offset (exclusive) of the declaration span.
	pub EndByte:u32,

	/// One-based start line of the span.
	pub StartLine:u32,

	/// One-based end line of the span.
	pub EndLine:u32,

	/// SHA-256 of the exact bytes in the span.
	pub SpanSha256:String,
}
