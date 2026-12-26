//! # Query::Demand::Evaluation::SourceInput: the interned source one lowering reads

/// The interned source one lowering reads.
#[salsa::input]
pub(in crate::Query::Demand) struct Struct {

	/// The repository-relative locator of the source file.
	Locator:String,

	/// The pinned commit ID the blob is read at.
	Revision:String,

	/// The demanded type name.
	Symbol:String,

	/// The source text of the blob.
	Text:String,
}
