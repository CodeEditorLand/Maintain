//! # Build::Package::Tests::Cache::Prune::Package_Cache_Prune_Evicts_Shape_Invalid_Markers: prune evicts markers whose shape is invalid

/// Prune evicts markers whose shape is invalid.
#[test]
fn Package_Cache_Prune_Evicts_Shape_Invalid_Markers() {
	let _Serial = Cache_Serial();

	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	Cache::Reset_Prune_State();

	let Temp = Temp::New("package-gc-shape");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "package-gc-shape");

	let Land =
		std::fs::canonicalize(Temp.Path.join("land")).expect("canonical land");

	let (First, ..) = Stage::Stage_Source_With_Decisions(&Source, &Plan);

	assert!(First.expect("first").Verification.Verified);

	assert_eq!(Package_Cache_Entries(&Land).len(), 2);

	let Manager = Hosted::Stage::Cache::Manager_Of(&Land);

	let Digest = "a".repeat(64);

	// Valid envelope, schema and output digest, but a copy marker whose output
	// is not an app directory and a stage marker with the wrong output count.
	let Copy_Output = Hosted::Stage::Cache::Output {
		At: String::from("elsewhere/not-app"),

		Digest: Digest.clone(),
	};

	let Copy_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Copy"),

		Generator: String::from("Maintain.Package.Copy@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Copy_Output.clone()
		]),

		Outputs: vec![Copy_Output],
	};

	let Copy_Key = Hosted::Cache::Key::Key::Of(
		Cache::Copy_Namespace,
		"malformed-copy-shape",
		"producer",
		"source",
	)
	.expect("copy shape key");

	Manager
		.Write(&Copy_Key, &Copy_Marker)
		.expect("write malformed copy marker");

	let Stage_Output = Hosted::Stage::Cache::Output {
		At: String::from("elsewhere/BUILD.json"),

		Digest: Digest.clone(),
	};

	let Stage_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Stage_Output.clone()
		]),

		Outputs: vec![Stage_Output],
	};

	let Stage_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-stage-shape",
		"producer",
		"source",
	)
	.expect("stage shape key");

	Manager
		.Write(&Stage_Key, &Stage_Marker)
		.expect("write malformed stage marker");

	// Non-canonical output digest and a stage marker whose app output is not
	// under its package root are also shape-invalid.
	let Bad_Digest_Output = Hosted::Stage::Cache::Output {
		At: String::from("pkg/app"),

		Digest: String::from("short"),
	};

	let Bad_Digest_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Copy"),

		Generator: String::from("Maintain.Package.Copy@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Bad_Digest_Output.clone(),
		]),

		Outputs: vec![Bad_Digest_Output],
	};

	let Bad_Digest_Key = Hosted::Cache::Key::Key::Of(
		Cache::Copy_Namespace,
		"malformed-copy-digest",
		"producer",
		"source",
	)
	.expect("bad digest key");

	Manager
		.Write(&Bad_Digest_Key, &Bad_Digest_Marker)
		.expect("write malformed digest marker");

	let Bad_App_Outputs = vec![
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/BUILD.json"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/SHA256SUMS.txt"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("elsewhere/app"),

			Digest: Digest.clone(),
		},
	];

	let Bad_App_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Bad_App_Outputs),

		Outputs: Bad_App_Outputs,
	};

	let Bad_App_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-stage-app",
		"producer",
		"source",
	)
	.expect("bad app key");

	Manager
		.Write(&Bad_App_Key, &Bad_App_Marker)
		.expect("write malformed app marker");

	// Empty generator identity and a stage marker whose sums file is outside
	// the package root are also shape-invalid.
	let Empty_Generator_Output = Hosted::Stage::Cache::Output {
		At: String::from("pkg/app"),

		Digest: Digest.clone(),
	};

	let Empty_Generator_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Copy"),

		Generator: String::new(),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Empty_Generator_Output.clone(),
		]),

		Outputs: vec![Empty_Generator_Output],
	};

	let Empty_Generator_Key = Hosted::Cache::Key::Key::Of(
		Cache::Copy_Namespace,
		"malformed-empty-generator",
		"producer",
		"source",
	)
	.expect("empty generator key");

	Manager
		.Write(&Empty_Generator_Key, &Empty_Generator_Marker)
		.expect("write empty generator marker");

	let Bad_Sums_Outputs = vec![
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/BUILD.json"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("other/SHA256SUMS.txt"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/app"),

			Digest: Digest.clone(),
		},
	];

	let Bad_Sums_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Bad_Sums_Outputs),

		Outputs: Bad_Sums_Outputs,
	};

	let Bad_Sums_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-stage-sums",
		"producer",
		"source",
	)
	.expect("bad sums key");

	Manager
		.Write(&Bad_Sums_Key, &Bad_Sums_Marker)
		.expect("write bad sums marker");

	// A copy-namespace marker recording the stage identity is shape-invalid.
	let Wrong_Stage_Output = Hosted::Stage::Cache::Output {
		At: String::from("pkg/app"),

		Digest: Digest.clone(),
	};

	let Wrong_Stage_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Wrong_Stage_Output.clone(),
		]),

		Outputs: vec![Wrong_Stage_Output],
	};

	let Wrong_Stage_Key = Hosted::Cache::Key::Key::Of(
		Cache::Copy_Namespace,
		"malformed-wrong-stage",
		"producer",
		"source",
	)
	.expect("wrong stage key");

	Manager
		.Write(&Wrong_Stage_Key, &Wrong_Stage_Marker)
		.expect("write wrong stage marker");

	// A stage marker repeating BUILD.json is shape-invalid.
	let Duplicate_Outputs = vec![
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/BUILD.json"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/BUILD.json"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/app"),

			Digest: Digest.clone(),
		},
	];

	let Duplicate_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Duplicate_Outputs),

		Outputs: Duplicate_Outputs,
	};

	let Duplicate_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-duplicate-output",
		"producer",
		"source",
	)
	.expect("duplicate output key");

	Manager
		.Write(&Duplicate_Key, &Duplicate_Marker)
		.expect("write duplicate output marker");

	// A copy marker with an empty input identity is shape-invalid.
	let Empty_Input_Output = Hosted::Stage::Cache::Output {
		At: String::from("pkg/app"),

		Digest: Digest.clone(),
	};

	let Empty_Input_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Copy"),

		Generator: String::from("Maintain.Package.Copy@1"),

		Input_Digest: String::new(),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Empty_Input_Output.clone(),
		]),

		Outputs: vec![Empty_Input_Output],
	};

	let Empty_Input_Key = Hosted::Cache::Key::Key::Of(
		Cache::Copy_Namespace,
		"malformed-empty-input",
		"producer",
		"source",
	)
	.expect("empty input key");

	Manager
		.Write(&Empty_Input_Key, &Empty_Input_Marker)
		.expect("write empty input marker");

	// Empty configuration identity and a copy identity recorded in the stage
	// namespace are also shape-invalid.
	let Empty_Config_Output = Hosted::Stage::Cache::Output {
		At: String::from("pkg/app"),

		Digest: Digest.clone(),
	};

	let Empty_Config_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Copy"),

		Generator: String::from("Maintain.Package.Copy@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::new(),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Empty_Config_Output.clone(),
		]),

		Outputs: vec![Empty_Config_Output],
	};

	let Empty_Config_Key = Hosted::Cache::Key::Key::Of(
		Cache::Copy_Namespace,
		"malformed-empty-config",
		"producer",
		"source",
	)
	.expect("empty config key");

	Manager
		.Write(&Empty_Config_Key, &Empty_Config_Marker)
		.expect("write empty config marker");

	let Wrong_Stage_Space_Output = Hosted::Stage::Cache::Output {
		At: String::from("pkg/app"),

		Digest: Digest.clone(),
	};

	let Wrong_Stage_Space_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Copy"),

		Generator: String::from("Maintain.Package.Copy@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Wrong_Stage_Space_Output.clone(),
		]),

		Outputs: vec![Wrong_Stage_Space_Output],
	};

	let Wrong_Stage_Space_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-stage-copy-stage",
		"producer",
		"source",
	)
	.expect("stage copy stage key");

	Manager
		.Write(&Wrong_Stage_Space_Key, &Wrong_Stage_Space_Marker)
		.expect("write stage copy stage marker");

	// A stage marker with an unknown output file name is shape-invalid.
	let Unknown_Outputs = vec![
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/BUILD.json"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/SHA256SUMS.txt"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/other.txt"),

			Digest: Digest.clone(),
		},
	];

	let Unknown_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Unknown_Outputs),

		Outputs: Unknown_Outputs,
	};

	let Unknown_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-unknown-output",
		"producer",
		"source",
	)
	.expect("unknown output key");

	Manager
		.Write(&Unknown_Key, &Unknown_Marker)
		.expect("write unknown output marker");

	// A stage marker repeating the app output is shape-invalid.
	let Duplicate_App_Outputs = vec![
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/BUILD.json"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/app"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/app"),

			Digest: Digest.clone(),
		},
	];

	let Duplicate_App_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(
			&Duplicate_App_Outputs,
		),

		Outputs: Duplicate_App_Outputs,
	};

	let Duplicate_App_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-duplicate-app",
		"producer",
		"source",
	)
	.expect("duplicate app key");

	Manager
		.Write(&Duplicate_App_Key, &Duplicate_App_Marker)
		.expect("write duplicate app marker");

	// A stage marker repeating SHA256SUMS.txt and a copy marker with a bare
	// relative `app` output are also shape-invalid.
	let Duplicate_Sums_Outputs = vec![
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/BUILD.json"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/SHA256SUMS.txt"),

			Digest: Digest.clone(),
		},
		Hosted::Stage::Cache::Output {
			At: String::from("pkg/SHA256SUMS.txt"),

			Digest: Digest.clone(),
		},
	];

	let Duplicate_Sums_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Stage"),

		Generator: String::from("Maintain.Package.Stage@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(
			&Duplicate_Sums_Outputs,
		),

		Outputs: Duplicate_Sums_Outputs,
	};

	let Duplicate_Sums_Key = Hosted::Cache::Key::Key::Of(
		Cache::Stage_Namespace,
		"malformed-duplicate-sums",
		"producer",
		"source",
	)
	.expect("duplicate sums key");

	Manager
		.Write(&Duplicate_Sums_Key, &Duplicate_Sums_Marker)
		.expect("write duplicate sums marker");

	let Relative_App_Output = Hosted::Stage::Cache::Output {
		At: String::from("app"),

		Digest: Digest.clone(),
	};

	let Relative_App_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Maintain.Package.Copy"),

		Generator: String::from("Maintain.Package.Copy@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&[
			Relative_App_Output.clone(),
		]),

		Outputs: vec![Relative_App_Output],
	};

	let Relative_App_Key = Hosted::Cache::Key::Key::Of(
		Cache::Copy_Namespace,
		"malformed-relative-app",
		"producer",
		"source",
	)
	.expect("relative app key");

	Manager
		.Write(&Relative_App_Key, &Relative_App_Marker)
		.expect("write relative app marker");

	assert_eq!(Package_Cache_Entries(&Land).len(), 17);

	let Report = Cache::Prune(&Land, None, Cache::Maximum_Entries);

	assert_eq!(Report.Scanned, 17);

	assert_eq!(Report.Corrupt, 15);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Failed, 0);

	let Remaining = Package_Cache_Entries(&Land);

	assert_eq!(Remaining.len(), 2);

	assert!(Remaining.iter().all(|Entry| {
		Entry.Name != "malformed-copy-shape"
			&& Entry.Name != "malformed-stage-shape"
			&& Entry.Name != "malformed-copy-digest"
			&& Entry.Name != "malformed-stage-app"
			&& Entry.Name != "malformed-empty-generator"
			&& Entry.Name != "malformed-stage-sums"
			&& Entry.Name != "malformed-wrong-stage"
			&& Entry.Name != "malformed-duplicate-output"
			&& Entry.Name != "malformed-empty-input"
			&& Entry.Name != "malformed-empty-config"
			&& Entry.Name != "malformed-stage-copy-stage"
			&& Entry.Name != "malformed-unknown-output"
			&& Entry.Name != "malformed-duplicate-app"
			&& Entry.Name != "malformed-duplicate-sums"
			&& Entry.Name != "malformed-relative-app"
	}));

	Cache::Reset_Prune_State();
}

use crate::Build::Package::{Cache, Stage};
use crate::Build::Package::Tests::Support::Cache::Cache_Serial::Fn as Cache_Serial;
use crate::Build::Package::Tests::Support::Cache::Package_Cache_Entries::Fn as Package_Cache_Entries;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
