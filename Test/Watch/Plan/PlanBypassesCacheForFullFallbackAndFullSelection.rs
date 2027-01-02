//! # Test::Watch::Plan::PlanBypassesCacheForFullFallbackAndFullSelection: a plan bypasses cache for full fallback and full verification selection.

/// A plan bypasses cache for full fallback and full verification selection.
#[test]
fn PlanBypassesCacheForFullFallbackAndFullSelection() {
	let Root = Repo_Root();

	let Selected = Gate_Plan(&Root);

	assert!(!Selected.Full_Fallback);

	assert!(!Selected.Bypasses_Cache());

	assert_eq!(Selected.To_JSON()["bypass_cache"], false);

	for ID in Selected.Stage_IDs() {
		assert!(
			LibraryMaintain::Build::Pipeline::Stage::Enum::From_ID(&ID).is_some(),
			"watch stage {ID} must resolve through Build::Pipeline::Stage"
		);
	}

	let Fallback = Map(
		&Root,
		&Batch::From_Paths(&Root, &[String::from("Unknown/Changed.txt")]),
	)
	.expect("fallback plan");

	assert!(Fallback.Full_Fallback);

	assert!(Fallback.Bypasses_Cache());

	assert_eq!(Fallback.To_JSON()["bypass_cache"], true);

	let mut Full = Selected.clone();

	Full.Full_Fallback = false;

	Full.Verification.Mode = LibraryMaintain::Validate::Select::Mode::Full;

	assert!(Full.Bypasses_Cache());

	assert_eq!(Full.To_JSON()["bypass_cache"], true);

	let mut Full_Fallback = Selected.clone();

	Full_Fallback.Full_Fallback = false;

	Full_Fallback.Verification.Mode =
		LibraryMaintain::Validate::Select::Mode::Full_Fallback;

	assert!(Full_Fallback.Bypasses_Cache());
}

use LibraryMaintain::Build::Watch::{Batch::Struct as Batch, Map::Fn as Map};

use crate::Support::Gate_Plan::Fn as Gate_Plan;
use crate::Support::Repo_Root::Fn as Repo_Root;
