//! # Build::Coordinator::Vocabulary::Stage_Kind: lifecycle vocabulary of one coordinated build stage

/// The typed kind of one build stage in a coordinator plan. This is the
/// opt-in Reactor coordinator's lifecycle vocabulary, not a `Build::Order`
/// procedure stage row and not a `Build::Pipeline::Stage::Enum`; labels overlap
/// those owners only in spelling (see the module contract).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Enum {
	/// Resolve the profile, route, environment and decision rows.
	Resolve,

	/// Verify or refresh the Rest fact snapshot before any consumer reads it.
	Facts,

	/// Derive generated mirrors from their source registries.
	Derive,

	/// Prepare the `Rest/Tree` handoff before a legacy build consumes it.
	Prepare,

	/// Run the legacy build command (`Maintain Legacy -- ...`).
	Execute,

	/// Compile the product tree (for example `Rest server`).
	Compile,

	/// Stage the compiled product for packaging.
	Stage,

	/// Build the Tauri/Cargo product.
	Build,

	/// Package the built artifact.
	Package,

	/// Verify the packaged artifact and the store.
	Verify,

	/// Settle the procedure receipt in the knowledge store.
	Settle,

	/// Report the built part sizes.
	Size,

	/// Any other named stage (for example an unknown export hook or a future
	/// Mountain pipeline stage).
	Named(String),
}

pub mod As_Str;
pub mod From_Hook;
pub mod From_Legacy_Stage;
pub mod Is_Read_Only;
