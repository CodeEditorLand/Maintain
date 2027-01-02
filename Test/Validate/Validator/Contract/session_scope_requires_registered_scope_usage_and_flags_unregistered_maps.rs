//! # Test::Validate::Validator::Contract::session_scope_requires_registered_scope_usage_and_flags_unregistered_maps: Session scope requires registered scope usage and flags unregistered maps.

/// Session scope requires registered scope usage and flags unregistered maps.
#[test]
fn session_scope_requires_registered_scope_usage_and_flags_unregistered_maps() {

	use Check::Session_Scope::Run;

	let Fixture = Scratch("session-scope");

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Owner =
		"Element/Cocoon/Source/Protocol/Ownership/ExtHostFrameOwnership.ts";

	// The migrated owner keeps CreateSessionScope and holds no module-level
	// map.
	Write_Fixture(&Fixture, Owner, &Read(Owner));

	let Migrated = Run(&Options);

	let Owner_Errors:Vec<String> = Migrated
		.Results
		.iter()
		.filter(|Each| {
			Each.Level == Report::Level::Error && Each.Detail.contains(Owner)
		})
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(Owner_Errors.is_empty(), "{Owner_Errors:?}");

	assert!(
		Migrated.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "no-unregistered-session-maps"
		}),

		"{:?}",

		Migrated.Results
	);

	// The deleted Legacy_Files row leaves no stale ratchet note for the owner.
	assert!(
		!Migrated.Results.iter().any(|Each| {
			Each.Check == "legacy-session-maps-stale"
				&& Each.Detail.contains(Owner)
		}),

		"{:?}",

		Migrated.Results
	);

	// Losing the shared scope usage from a registered owner is an Error.
	Write_Fixture(&Fixture, Owner, "export const Detached = 1;\n");

	let Missing = Run(&Options);

	assert!(
		Missing.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "session-scope-registration-missing"
				&& Each.Detail.contains(Owner)

				&& Each.Detail.contains("CreateSessionScope")
		}),

		"{:?}",

		Missing.Results
	);

	// Fresh module-level Map/Set declarations in a scanned root are reported
	// per line; the migrated owner is no longer on the Legacy_Files ratchet.
	let Fresh =
		"Element/Cocoon/Source/Protocol/Ownership/FreshOwnershipState.ts";

	Write_Fixture(
		&Fixture,

		Fresh,

		"const FreshHandles = new Map<string, number>();\nconst FreshWithheld = new Set<number>();\n",
	);

	Write_Fixture(
		&Fixture,

		Owner,

		"const SuppressedHandles = new Map<string, Set<number>>();\n",
	);

	let Unregistered = Run(&Options);

	let Hits:Vec<&Report::Result> = Unregistered
		.Results
		.iter()
		.filter(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "no-unregistered-session-maps"
		})
		.collect();

	for Expected in [
		"FreshOwnershipState.ts:1:",

		"FreshOwnershipState.ts:2:",

		"ExtHostFrameOwnership.ts:1:",
	] {
		assert!(
			Hits.iter().any(|Each| {
				Each.Detail.contains(Expected)

					&& Each.Detail.contains("is not registered session state")
			}),

			"{Expected} missing from {:?}",

			Hits.iter().map(|Each| &Each.Detail).collect::<Vec<_>>()
		);
	}

	assert!(
		!Hits.iter().any(|Each| {
			Each.Detail.contains("exceeds the recorded legacy ratchet")
		}),

		"{:?}",

		Hits.iter().map(|Each| &Each.Detail).collect::<Vec<_>>()
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Core::Read::Fn as Read;
use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
