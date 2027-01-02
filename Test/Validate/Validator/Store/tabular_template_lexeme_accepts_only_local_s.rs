//! # Test::Validate::Validator::Store::tabular_template_lexeme_accepts_only_local_s: Tabular template lexeme accepts only local s.

/// Tabular template lexeme accepts only local s.
#[test]
fn tabular_template_lexeme_accepts_only_local_s() {

	use Check::Tabular_Template_Lexeme::Run;

	let Fixture = Scratch("tabular-template-lexeme");

	let Relative = "Substrate/Tabular/Source/Template.rs";

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		..Options::ValidateModelOptionsRow::default()
	};

	Write_Fixture(
		&Fixture,

		Relative,

		"//! local lexeme\n\nL! {\n\tlocal S\n}\n\nuse Lexeme::L;\n",
	);

	let Good = Run(&Validate_Options);

	assert!(
		Good.Results.iter().all(|Each| Each.Level != Report::Level::Error),

		"{:?}",

		Good.Results
	);

	Write_Fixture(
		&Fixture,

		Relative,

		"L! {\n\tlocal S\n\tatom Probe = quote { #Input };\n}\n\nuse Lexeme::L;\n",
	);

	let Bad_Atom = Run(&Validate_Options);

	assert!(
		Bad_Atom.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error && Each.Check == "lexeme-atom"
		}),

		"{:?}",

		Bad_Atom.Results
	);

	Write_Fixture(&Fixture, Relative, "L! {\n\tlocal T\n}\n\nuse Lexeme::L;\n");

	let Bad_Name = Run(&Validate_Options);

	assert!(
		Bad_Name.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error && Each.Check == "lexeme-name"
		}),

		"{:?}",

		Bad_Name.Results
	);

	Write_Fixture(&Fixture, Relative, "L! {\n\tlocal S\n}\nL! {\n\tlocal S\n}\n");

	let Bad_Blocks = Run(&Validate_Options);

	assert!(
		Bad_Blocks.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error && Each.Check == "lexeme-blocks"
		}),

		"{:?}",

		Bad_Blocks.Results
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
