//! # Repository::Gitlink::Sync::Init::Counts: what one run did

/// What one run did, in the order the report prints it.
#[derive(Clone)]
pub struct InitCountsRow {
	/// Submodules cloned in this run.
	pub Cloned: usize,

	/// Submodules already initialised before this run.
	pub Already: usize,

	/// Submodules declared in `.gitmodules` but absent from the index.
	pub Declared: usize,

	/// Submodules whose clone attempt failed.
	pub Failed: usize,
}

// Canonical RepositoryInitCountsRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	InitCountsRowKind,
	"RepositoryInitCountsRow",
	InitCountsRow,
	Columns = ["Cloned", "Already", "Declared", "Failed"]
);

/// Canonical Container row for one InitCountsRow.
pub type InitCountsRowContainer = Carrier::Row<InitCountsRowKind>;

impl InitCountsRow {
	/// Wraps this InitCountsRow row as one canonical Container row.
	pub fn As_Container(&self) -> InitCountsRowContainer {
		InitCountsRowContainer::From_Body(
			format!("RepositoryInitCountsRow:{}", self.Cloned),
			self.clone(),
		)
	}
}
