//! # Test::Validate::Validator::Store::store_domain_names_flags_tokens_not_comments: Store domain names flags tokens not comments.

/// Store domain names flags tokens not comments.
#[test]
fn store_domain_names_flags_tokens_not_comments() {

	use Check::Store_Domain_Names::Run;

	let Fixture = Scratch("store-domain-names");

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Source/Probe.rs",

		"pub fn Wire() -> String {\n\tlet Name = \"createDecorator\";\n\tlet registerChannel = 1usize;\n\tformat!(\"{Name}:{registerChannel}\")\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Source/Documentation.rs",

		"//! The upstream `registerChannel('id', ...)` and `createDecorator<T>` names belong to the Elements.\npub fn Clean() -> bool { true }\n",
	);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "domain-name"
				&& Each.Detail.contains("Substrate/Store/Source/Probe.rs")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		!Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Detail.contains("Substrate/Store/Source/Documentation.rs")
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
