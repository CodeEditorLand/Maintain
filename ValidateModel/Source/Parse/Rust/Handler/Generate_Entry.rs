//! # ValidateModel::Parse::Rust::Handler::Generate_Entry: leaf

/// One entry of a `generate_handler![...]` command list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Command function name (last path segment).
	pub Name: String,

	/// `feature:<name>` when the entry is `#[cfg(feature = "...")]`-gated, the
	/// raw cfg predicate otherwise, `None` when unconditional.
	pub Cfg: Option<String>,
}
