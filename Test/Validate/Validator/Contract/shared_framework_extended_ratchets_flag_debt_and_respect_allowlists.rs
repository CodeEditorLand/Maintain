//! # Test::Validate::Validator::Contract::shared_framework_extended_ratchets_flag_debt_and_respect_allowlists: Shared framework extended ratchets flag debt and respect allowlists.

/// Shared framework extended ratchets flag debt and respect allowlists.
#[test]
fn shared_framework_extended_ratchets_flag_debt_and_respect_allowlists() {

	use Check::Shared_Framework::{Baseline_Relative, Run};

	let Fixture = Scratch("shared-framework-extended");

	Write_Fixture(&Fixture, Baseline_Relative, &Shared_Framework_Baseline(&[]));

	Write_Fixture(
		&Fixture,

		"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Table/Payload_Table.rs",

		"pub(crate) const Disabled:&[&str] = &[\"PartZIndex\"];\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Debt.rs",

		"pub fn Debt() {\n\tstd::fs::write(\"a\", \"b\").unwrap();\n\tlet _ = regex::Regex::new(\"a\").unwrap();\n\tlet _ = std::time::Instant::now();\n\tlet _ = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);\n\tlet mut Hasher = std::collections::hash_map::DefaultHasher::new();\n\tfn Write_Atomic() {}\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Sample/Debt.ts",

		"export const Debt = () => {\n\tconst Now = Date.now();\n\tconst Mono = performance.now();\n\tconst Current = new Date();\n\tconst Timer = setTimeout(() => {}, 1);\n\tconst Interval = setInterval(() => {}, 1);\n\treturn { Now, Mono, Current, Timer, Interval };\n};\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Cocoon/Source/Sample/Format.ts",

		"export const Format = (Millis: number) => new Date(Millis).toISOString();\n",
	);

	// Hosted/Common owners and legitimate exceptions are allowlisted.
	Write_Fixture(
		&Fixture,

		"Substrate/Hosted/Source/Time/System_Clock.rs",

		"pub fn Now() { let _ = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH); }\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Hosted/Source/File/Port/Local.rs",

		"pub fn Write() { std::fs::write(\"a\", \"b\").unwrap(); }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/ApplicationState/State/ApplicationState/GetWorkSpaceIdentifier.rs",

		"pub fn ID() { let mut Hasher = DefaultHasher::new(); }\n",
	);

	// The digest owner is not allowlisted for DefaultHasher either: only the
	// persisted/external-ID sites above keep it.
	Write_Fixture(
		&Fixture,

		"Substrate/Hosted/Source/Digest/Sample.rs",

		"pub fn Hash() { let mut Hasher = DefaultHasher::new(); }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/ApplicationState/State/ApplicationState/Other.rs",

		"pub fn Other() { let mut Hasher = DefaultHasher::new(); }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Common/TypeScript/Function/Clock.ts",

		"export const Now = () => Date.now() + performance.now();\nexport const Timer = () => setTimeout(() => {}, 1);\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Wind/Source/Shim/AsyncProxy.ts",

		"export const Timer = () => setTimeout(() => {}, 1);\n",
	);

	// Generated, test, vendored and test-harness files never count.
	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Workbench/TestHarness/vendor/xterm.mjs",

		"export const Now = Date.now();\nconst Timer = setTimeout(() => {}, 1);\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/Sample.ts",

		"export const Now = Date.now();\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Sample/Debt.test.ts",

		"export const Now = Date.now();\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Sample.rs",

		"pub fn Fixture() { std::fs::write(\"a\", \"b\").unwrap(); }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Ignored.rs",

		"#[cfg(test)]\nmod Test {\n\tfn Leak() {\n\t\tlet _ = reqwest::Client::new();\n\t\tstd::fs::write(\"a\", \"b\").unwrap();\n\t}\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Leak_Test.rs",

		"pub fn Leak() { let _ = std::fs::write(\"a\", \"b\"); }\n",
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

	let Expected = [
		("direct_fs_write", "Element/Sample/Source/Debt.rs:2"),

		("raw_regex_compile", "Element/Sample/Source/Debt.rs:3"),

		("ambient_clock", "Element/Sample/Source/Debt.rs:4"),

		("epoch_conversion", "Element/Sample/Source/Debt.rs:5"),

		("default_hasher", "Element/Sample/Source/Debt.rs:6"),

		("default_hasher", "Substrate/Hosted/Source/Digest/Sample.rs:1"),

		(
			"default_hasher",

			"Element/Mountain/Configuration/Source/ApplicationState/State/ApplicationState/Other.rs:1",
		),

		("local_atomic_write", "Element/Sample/Source/Debt.rs:7"),

		("raw_ts_clock", "Element/Sky/Source/Sample/Debt.ts:2"),

		("raw_ts_timer", "Element/Sky/Source/Sample/Debt.ts:5"),
	];

	for (ID, Location) in Expected {
		assert!(
			Errors.iter().any(|Each| {
				Each.contains(&format!("ratchet {ID} regressed"))

					&& Each.contains(Location)
			}),

			"{ID}: {Errors:?}"
		);
	}

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("ratchet ambient_clock regressed")

				&& Each.contains("2 occurrence(s) > baseline 0")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("ratchet raw_ts_clock regressed")

				&& Each.contains("3 occurrence(s) > baseline 0")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("ratchet raw_ts_timer regressed")

				&& Each.contains("2 occurrence(s) > baseline 0")
		}),

		"{Errors:?}"
	);

	let Ignored = [
		"System_Clock.rs",

		"File/Port/Local.rs",

		"GetWorkSpaceIdentifier.rs",

		"Function/Clock.ts",

		"Shim/AsyncProxy.ts",

		"xterm.mjs",

		"Generated/Sample.ts",

		"Debt.test.ts",

		"ReactorConformance/Sample.rs",

		"Ignored.rs",

		"Leak_Test.rs",

		"Sample/Format.ts",
	];

	for Path in Ignored {
		assert!(
			!Errors.iter().any(|Each| Each.contains(Path)),

			"{Path}: {Errors:?}"
		);
	}

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
use crate::Support::Fixture::Shared_Framework_Baseline::Fn as Shared_Framework_Baseline;
