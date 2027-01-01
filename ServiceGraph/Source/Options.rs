//! # ServiceGraph::Options: inputs to the static analysis
//!
//! ## Contract
//!
//! - `ServiceGraphOptionsRow`: optional source overrides and the `Witness` / `IncludeUnknown`
//!   switches. `Default` keeps `Witness:true`, `IncludeUnknown:false` and no
//!   overrides.
//!
//! ## Limits
//!
//! - No facts override; `Validate` always reads the generated Rest fact tree.

/// Inputs to the static service-graph analysis.
#[derive(Debug, Clone)]
pub struct ServiceGraphOptionsRow {

	/// Emit the `Disable::Witness` impact warnings.
	pub Witness: bool,

	/// Override the vendored editor source root relative to the Land root.
	pub EditorSource: Option<String>,

	/// Override the `CelServicesProbe` declaration path.
	pub BagDeclaration: Option<String>,

	/// Override the `CELExposeAccessor` source path.
	pub AccessorSource: Option<String>,

	/// Override the shell directories scanned for `__CEL_SERVICES__` reads.
	pub ReaderDirectories: Option<Vec<String>>,

	/// Override Mountain's authored Rust source root.
	pub MountainSource: Option<String>,

	/// Include `unknown` sides in profile prune candidates.
	pub IncludeUnknown: bool,
}

impl Default for ServiceGraphOptionsRow {

	fn default() -> Self {
		Self {
			Witness: true,

			EditorSource: None,

			BagDeclaration: None,

			AccessorSource: None,

			ReaderDirectories: None,

			MountainSource: None,

			IncludeUnknown: false,
		}
	}
}

// Canonical ServiceGraphServiceGraphOptionsRow Container kind (`Body =
// Struct`).
Carrier::Define_Container_Kind!(
	ServiceGraphOptionsRowKind,

	"ServiceGraphServiceGraphOptionsRow",

	ServiceGraphOptionsRow,

	Columns = [
		"Witness",

		"EditorSource",

		"BagDeclaration",

		"AccessorSource",

		"ReaderDirectories",

		"MountainSource",

		"IncludeUnknown"
	]
);

/// Canonical Container row for one ServiceGraphOptionsRow.
pub type ServiceGraphOptionsRowContainer =
	Carrier::Row<ServiceGraphOptionsRowKind>;

impl ServiceGraphOptionsRow {

	/// Wraps this ServiceGraphOptionsRow row as one canonical Container row.
	pub fn As_Container(&self) -> ServiceGraphOptionsRowContainer {
		ServiceGraphOptionsRowContainer::From_Body(
			format!("ServiceGraphServiceGraphOptionsRow:{}", self.Witness),

			self.clone(),
		)
	}
}
