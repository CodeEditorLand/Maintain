//! # Build::Pipeline::Maintenance::Retired_Checkpoint_Row: Whether one
//! verification-ledger entry is a retired `maintain-regenerate` checkpoint row
//! whose name is not a current `Build::Pipeline::Stage::Enum::All()` checkpoint key.
//! Shared with the one generic maintenance prune so Pipeline, Regenerate and
//! Watch cycles all retire renamed stages in the same pass.

/// Whether one verification-ledger entry is a retired `maintain-regenerate`
/// checkpoint row whose name is not a current `Build::Pipeline::Stage::Enum::All()`
/// checkpoint key. Shared with the one generic maintenance prune so Pipeline,
/// Regenerate and Watch cycles all retire renamed stages in the same pass.
pub fn Fn(Entry: &Hosted::Cache::Entry::Entry) -> bool {
	Entry.Namespace == "maintain-regenerate"
		&& !Stage::All()
			.iter()
			.any(|Each| Each.Checkpoint_Key() == Entry.Name.as_str())
}

use crate::Build::Pipeline::{
	Stage::Enum as Stage,
};
