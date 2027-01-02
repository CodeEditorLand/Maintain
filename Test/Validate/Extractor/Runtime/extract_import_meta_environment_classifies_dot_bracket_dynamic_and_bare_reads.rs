//! # Test::Validate::Extractor::Runtime::extract_import_meta_environment_classifies_dot_bracket_dynamic_and_bare_reads: Extract import meta environment classifies dot bracket dynamic and bare reads.

/// Extract import meta environment classifies dot bracket dynamic and bare
/// reads.
#[test]
fn extract_import_meta_environment_classifies_dot_bracket_dynamic_and_bare_reads()
 {
	let Accesses = Parse::TypeScript::Environment::Extract_Import_Meta_Environment::Fn("import.meta.env.DEV; import.meta.env.TierIPC; import.meta.env['X']; import.meta.env[Key]; import.meta.env;", "Sample.ts")
		.expect("OXC parses");

	let Observed: Vec<(Parse::TypeScript::Environment::Environment_Kind::Enum, Option<String>)> =
		Accesses.into_iter().map(|Each| (Each.Kind, Each.Key)).collect();

	assert_eq!(
		Observed,
		vec![
			(Parse::TypeScript::Environment::Environment_Kind::Enum::Dot, Some(String::from("DEV"))),
			(Parse::TypeScript::Environment::Environment_Kind::Enum::Dot, Some(String::from("TierIPC"))),
			(Parse::TypeScript::Environment::Environment_Kind::Enum::Bracket, Some(String::from("X"))),
			(Parse::TypeScript::Environment::Environment_Kind::Enum::Dynamic, None),
			(Parse::TypeScript::Environment::Environment_Kind::Enum::Bare, None),
		]
	);
}

use ::ValidateModel::Parse;
