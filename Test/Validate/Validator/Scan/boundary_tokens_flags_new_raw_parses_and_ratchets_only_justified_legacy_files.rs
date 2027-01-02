//! # Test::Validate::Validator::Scan::boundary_tokens_flags_new_raw_parses_and_ratchets_only_justified_legacy_files: Boundary tokens flags new raw parses and ratchets only justified legacy files.

/// Boundary tokens flags new raw parses and ratchets only justified legacy files.
#[test]
fn boundary_tokens_flags_new_raw_parses_and_ratchets_only_justified_legacy_files()

 {

	use Check::Boundary_Tokens::Run;

	let Fixture = Scratch("boundary-tokens");

	Write_Fixture(
		&Fixture,

		"Element/Cocoon/Source/Protocol/Reverse/Sample.ts",

		"export const Parsed = JSON.parse(Text);\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/IPC/ChannelServer/Sample.rs",

		"pub fn Fn(Text:&str) -> serde_json::Value { serde_json::from_str(Text).unwrap_or_default() }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Function/Sky/Bridge/InstallWebView.ts",

		"export const Legacy1 = JSON.parse(Message);\n\
		 export const Legacy2 = JSON.parse(Message);\n\
		 export const Legacy3 = JSON.parse(Message);\n\
		 export const Legacy4 = JSON.parse(Message);\n\
		 export const Legacy5 = JSON.parse(Message);\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Cocoon/Source/Protocol/Reverse/Allowed.ts",

		"// boundary-runtime intentional third-party bridge\nexport const Allowed = JSON.parse(Text);\n",
	);

	let Padding = "x".repeat(200_000);

	Write_Fixture(
		&Fixture,

		"Element/Cocoon/Source/Protocol/Reverse/Large.ts",

		&format!("export const Large = \"{Padding}\";\n"),
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Options);

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert_eq!(Errors.len(), 3, "{Errors:?}");

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Sample.ts:1") && Each.contains("JSON.parse(")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Sample.rs:1")

				&& Each.contains("serde_json::from_str")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("InstallWebView.ts:5")

				&& Each.contains("exceeds the recorded legacy ratchet")
		}),

		"{Errors:?}"
	);

	assert!(Errors.iter().all(|Each| !Each.contains("Allowed")), "{Errors:?}");

	assert_eq!(Outcome.Counts().Error, 3);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Check == "legacy-raw-json" && Each.Level == Report::Level::Info
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Check == "legacy-raw-json-stale"
				&& Each.Level == Report::Level::Info
		}),

		"{:?}",

		Outcome.Results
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
