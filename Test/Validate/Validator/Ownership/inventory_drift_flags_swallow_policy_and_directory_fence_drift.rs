//! # Test::Validate::Validator::Ownership::inventory_drift_flags_swallow_policy_and_directory_fence_drift: Inventory drift flags swallow policy and directory fence drift.

/// Inventory drift flags swallow policy and directory fence drift.
#[test]
fn inventory_drift_flags_swallow_policy_and_directory_fence_drift() {

	use Check::Inventory_Drift::Run;

	let Fixture = Scratch("inventory-drift");

	let Graph = "Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts";

	Write_Fixture(
		&Fixture,

		"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Swallow.rs",

		"pub const Const:&[(&str, &str, &str)] = &[\n\t(\"statusbar:set\", \"Native\", \"Wind\"),\n\t(\"telemetry:*\", \"Discard\", \"Wind\"),\n];\n",
	);

	Write_Fixture(
		&Fixture,

		Graph,

		"export const SurfaceDescriptorRows: readonly SurfaceDescriptor[] = [\n\t{\n\t\tFamily: \"SwallowPolicy\",\n\t\tGuard: \"SWALLOW:Wind\",\n\t\tMember: \"statusbar:set\",\n\t},\n\t{\n\t\tFamily: \"SwallowPolicy\",\n\t\tGuard: \"DISCARD:Wind\",\n\t\tMember: \"telemetry:*\",\n\t},\n];\n\nexport const SurfaceDescriptorCount = 2;\n",
	);

	let Shared = "Element/Maintain/Runtime/Source/Runtime/Walk/Skip";

	Write_Fixture(
		&Fixture,

		&format!("{Shared}/Build.rs"),

		"pub const Const:&[&str] = &[\"alpha\", \"beta\"];\n",
	);

	for Leaf in ["Dependency.rs", "Generated.rs", "Cache.rs"] {
		Write_Fixture(
			&Fixture,

			&format!("{Shared}/{Leaf}"),

			"pub const Const:&[&str] = &[];\n",
		);
	}

	let Lists = [
		"Element/Maintain/Configuration/Source/Gate/Shell/Skip.rs",

		"Element/Maintain/RunWatcher/Source/Skip.rs",

		"Element/Exchange/Configuration/Source/Atlas/Skip.rs",
	];

	for List in Lists {
		Write_Fixture(
			&Fixture,

			List,

			"pub const Const:&[&str] = &[\"alpha\", \"beta\"];\n",
		);
	}

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "swallow-map"
				&& Each.Detail.contains("2 declared Common Route::Swallow rows")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		!Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error && Each.Check == "swallow-map"
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		!Outcome.Results.iter().any(|Each| Each.Check == "directory-fence"),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "directory-fence-shared"
				&& Each.Detail.contains("2 directory names")
		}),

		"{:?}",

		Outcome.Results
	);

	Write_Fixture(
		&Fixture,

		Graph,

		"export const SurfaceDescriptorRows: readonly SurfaceDescriptor[] = [\n\t{\n\t\tFamily: \"SwallowPolicy\",\n\t\tGuard: \"SWALLOW:Wind\",\n\t\tMember: \"statusbar:set\",\n\t},\n];\n\nexport const SurfaceDescriptorCount = 1;\n",
	);

	Write_Fixture(
		&Fixture,

		Lists[0],

		"pub const Const:&[&str] = &[\"alpha\"];\n",
	);

	let Drift = Run(&Validate_Options);

	let Errors:Vec<String> = Drift
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("swallow-map")

				&& Each.contains(
					"stale SurfaceDescriptor swallow policy: missing telemetry:* -> DISCARD/None",
				)
		}),

		"{Errors:?}"
	);

	assert!(
		Drift.Results.iter().any(|Each| {
			Each.Level == Report::Level::Warning
				&& Each.Check == "directory-fence"
				&& Each.Detail.contains(
					"Gate/Shell/Skip.rs drifts from Runtime/Walk/Skip: missing [beta]; extra []",
				)
		}),

		"{:?}",

		Drift.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
