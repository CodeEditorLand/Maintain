//! # Test::Validate::Extractor::Runtime::extract_import_meta_environment_classifies_dot_bracket_dynamic_and_bare_reads: Extract import meta environment classifies dot bracket dynamic and bare reads.

/// Extract import meta environment classifies dot bracket dynamic and bare reads.
#[test]
fn extract_import_meta_environment_classifies_dot_bracket_dynamic_and_bare_reads()

 {

	let Accesses = Parse::Extract_Import_Meta_Environment("import.meta.env.DEV; import.meta.env.TierIPC; import.meta.env['X']; import.meta.env[Key]; import.meta.env;", "Sample.ts")
		.expect("OXC parses");

	let Observed:Vec<(Parse::Environment_Kind, Option<String>)> =
		Accesses.into_iter().map(|Each| (Each.Kind, Each.Key)).collect();

	assert_eq!(
		Observed,

		vec![
			(Parse::Environment_Kind::Dot, Some(String::from("DEV"))),

			(Parse::Environment_Kind::Dot, Some(String::from("TierIPC"))),

			(Parse::Environment_Kind::Bracket, Some(String::from("X"))),

			(Parse::Environment_Kind::Dynamic, None),

			(Parse::Environment_Kind::Bare, None),
		]
	);
}

use ::ValidateModel::Parse;
