//! # Repository::Gitlink::Sync::Init::Counts: what one run did

/// What one run did, in the order the report prints it.
pub(crate) struct Struct {

	/// Submodules cloned in this run.
	pub Cloned:usize,

	/// Submodules already initialised before this run.
	pub Already:usize,

	/// Submodules declared in `.gitmodules` but absent from the index.
	pub Declared:usize,

	/// Submodules whose clone attempt failed.
	pub Failed:usize,
}
