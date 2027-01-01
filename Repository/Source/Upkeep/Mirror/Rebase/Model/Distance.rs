//! # Repository::Upkeep::Mirror::Rebase::Model::Distance: How far one repository's two branches sit apart, and the commits they name.

/// How far one repository's two branches sit apart, and the commits they name.
#[derive(Clone)]
pub struct ModelDistance {
	/// Commits `Patch` carries that `Mirror` does not.
	pub Ahead: usize,

	/// Commits `Mirror` carries that `Patch` does not.
	pub Behind: usize,

	/// The commit `Patch` names.
	pub From: git2::Oid,

	/// The commit `Mirror` names.
	pub Onto: git2::Oid,
}

// Canonical RepositoryModelDistance Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ModelDistanceKind,
	"RepositoryModelDistance",
	ModelDistance,
	Columns = ["Ahead", "Behind", "From", "Onto"]
);

/// Canonical Container row for one ModelDistance.
pub type ModelDistanceContainer = Carrier::Row<ModelDistanceKind>;

impl ModelDistance {
	/// Wraps this ModelDistance row as one canonical Container row.
	pub fn As_Container(&self) -> ModelDistanceContainer {
		ModelDistanceContainer::From_Body(
			format!("RepositoryModelDistance:{}", self.Ahead),
			self.clone(),
		)
	}
}
