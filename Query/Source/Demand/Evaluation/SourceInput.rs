//! # Query::Demand::Evaluation::SourceInput: the interned source and import closure one lowering reads

/// The interned source one lowering reads.
#[salsa::input]
pub(in crate::Demand) struct EvaluationSourceInput {
	/// The repository-relative locator of the source file.
	pub Locator: String,

	/// The pinned commit ID the blob is read at.
	pub Revision: String,

	/// The demanded type name.
	pub Symbol: String,

	/// The source text of the blob.
	pub Text: String,

	/// The JSON-encoded import closure (`Evaluation::Dependency::Struct`
	/// list), read at the same pinned revision and ordered dependencies first.
	pub Dependency: String,
}
