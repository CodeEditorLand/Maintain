//! # Test::Validate::Validator::Contract::runtime_ts_flags_runtime_parser_calls_and_client_imports: Runtime TypeScript flags runtime parser calls and client imports.

/// Runtime TypeScript flags runtime parser calls and client imports.
#[test]
fn runtime_ts_flags_runtime_parser_calls_and_client_imports() {

	use Check::Runtime_Ts::Run;

	let Fixture = Scratch("runtime-ts");

	Write_Fixture(
		&Fixture,

		"Cargo.toml",

		"[workspace]\nmembers = [\"Element/Mountain\"]\n\n[workspace.dependencies]\nSyntactic = { path = \"Substrate/Syntactic\" }\nHosted = { path = \"Substrate/Hosted\" }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Cargo.toml",

		"[package]\nname = \"Mountain\"\nversion = \"0.0.1\"\n\n[dependencies]\nSyntactic = { workspace = true }\nHosted = { workspace = true }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/Runtime/App.rs",

		"pub fn Run() {\n\tlet _ = Syntactic::Parse::Fn(\"x\");\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/Binary/Host/Debug/Probe.rs",

		"pub fn Probe() {\n\tScript::Bind(\"x\");\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/Library/Script.rs",

		"pub fn Bind() {\n\tScript::Bind(\"x\");\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/Runtime/Test.rs",

		"pub fn Test() {\n\tlet _ = Syntactic::Parse::Fn(\"x\");\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Runtime/App.ts",

		"import ts from \"typescript\";\nexport const X = ts.transpile(\"a\");\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Runtime/Clean.ts",

		"export const Clean = 1;\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Runtime/App.test.ts",

		"import ts from \"typescript\";\nexport const X = ts.transpile(\"a\");\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/package.json",

		"{\"dependencies\":{\"typescript\":\"^5.0.0\"}}\n",
	);

	let Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert_eq!(Errors.len(), 3, "{Errors:?}");

	assert!(
		Errors.iter().any(|Each| {
			Each.contains(
				"runtime TypeScript parse/bind/transpile in product runtime source",
			) && Each.contains(
				"Element/Mountain/Configuration/Source/Runtime/App.rs:2",
			)
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("runtime TypeScript compile/parse in client module")

				&& Each.contains(
					"Element/Sky/Source/Runtime/App.ts:1 typescript import",
				)
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("runtime TypeScript compile/parse in client module")

				&& Each.contains(
					"Element/Sky/Source/Runtime/App.ts:2 ts.transpile",
				)
		}),

		"{Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| {
			Each.contains("Runtime/Test.rs")

				|| Each.contains("App.test.ts")

				|| Each.contains("Clean.ts")
		}),

		"{Errors:?}"
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Warning
				&& Each.Check
					== "TypeScript parser crate in Mountain runtime dependency closure"
				&& Each.Detail.contains("Syntactic <- Mountain -> Syntactic")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Warning
				&& Each.Check == "debug-host runtime TypeScript bind"
				&& Each.Detail.contains("Binary/Host/Debug/Probe.rs:2")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Warning
				&& Each.Check == "runtime TypeScript bind wrapper"
				&& Each.Detail.contains("Library/Script.rs:2")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Warning
				&& Each.Check
					== "TypeScript parser/transpiler in runtime dependencies"
				&& Each.Detail.contains(
					"Element/Sky/package.json: 'typescript' is a runtime dependency",
				)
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
