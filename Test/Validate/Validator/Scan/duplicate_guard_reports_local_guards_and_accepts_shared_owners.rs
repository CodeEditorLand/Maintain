//! # Test::Validate::Validator::Scan::duplicate_guard_reports_local_guards_and_accepts_shared_owners: Duplicate guard reports local guards and accepts shared owners.

/// Duplicate guard reports local guards and accepts shared owners.
#[test]
fn duplicate_guard_reports_local_guards_and_accepts_shared_owners() {

	use Check::Duplicate_Guard::Run;

	let Fixture = Scratch("duplicate-guard-dirty");

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Test/Dirty.rs",

		"struct Environment_Guard {\n\tName:&'static str,\n}\n\nstatic SERIAL:Mutex<()> = Mutex::new(());\n\nstruct Temp {\n\tRoot:PathBuf,\n}\n\nimpl Drop for Temp {\n\tfn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }\n}\n\nfn Write(Root:&Path, Relative:&str, Text:&str) {\n\tstd::fs::write(Root.join(Relative), Text).expect(\"write\");\n}\n\nfn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Exchange/Test/Dirty.rs",

		"fn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Test/Dirty.rs",

		"fn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Water/Core/Test/Dirty.rs",

		"struct Environment_Guard {\n\tName:&'static str,\n}\n\nfn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/ValidateModel/Test/Dirty.rs",

		"struct Environment_Guard {\n\tName:&'static str,\n}\n\nfn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Dependency/Test/Dirty.rs",

		"struct Environment_Guard {\n\tName:&'static str,\n}\n\nfn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Water/Shock/Test/Dirty.rs",

		"fn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Tests.rs",

		"struct Temp {\n\tRoot:PathBuf,\n}\n\nfn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Inline.rs",

		"#[cfg(test)]\nmod Tests {\n\tstruct Environment_Guard {\n\t\tName:&'static str,\n\t}\n\n\tfn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Nested/Tests.rs",

		"struct Temp {\n\tRoot:PathBuf,\n}\n\nfn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Nested/Test/Dirty.rs",

		"fn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Helper.rs",

		"#[cfg(test)]\nfn Helper() -> PathBuf {\n\tstd::env::temp_dir().join(\"dirty\")\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Attribute.rs",

		"#[cfg(test)]\n#[allow(dead_code)]\nfn Attribute() -> PathBuf {\n\tstd::env::temp_dir().join(\"dirty\")\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Public.rs",

		"#[cfg(test)]\npub mod Inline {\n\tfn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Single.rs",

		"#[cfg(test)]\nfn Single() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n\n#[cfg(test)]\nstatic SERIAL:Mutex<()> = Mutex::new(());\n\n#[cfg(test)]\nstruct Environment_Guard { Name:&'static str, }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Async.rs",

		"#[cfg(test)]\n#[tokio::test]\nasync fn Async_Dirty() -> PathBuf {\n\tstd::env::temp_dir().join(\"dirty\")\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/String.rs",

		"#[cfg(test)]\nmod Tests {\n\tfn Braces() -> &'static str {\n\t\t\"}\"\n\t}\n\n\tfn Dirty() -> PathBuf {\n\t\tstd::env::temp_dir().join(\"dirty\")\n\t}\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Raw.rs",

		"#[cfg(test)]\nmod Tests {\n\tconst Text:&str = r#\"}\"#;\n\n\tfn Dirty() -> PathBuf {\n\t\tstd::env::temp_dir().join(\"dirty\")\n\t}\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Direct.rs",

		"#[test]\nfn Direct() -> PathBuf {\n\tstd::env::temp_dir().join(\"dirty\")\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Tests/Dirty.rs",

		"fn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Multiline.rs",

		"#[cfg(test)]\nfn Multiline() -> PathBuf\n{\n\tstd::env::temp_dir().join(\"dirty\")\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Chars.rs",

		"#[cfg(test)]\nmod Tests {\n\t/* } */\n\tfn Brace() -> char { '{' }\n\n\tfn Dirty() -> PathBuf {\n\t\tstd::env::temp_dir().join(\"dirty\")\n\t}\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Module.rs",

		"#[cfg(test)]\nmod Fixtures;\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Fixtures.rs",

		"struct Environment_Guard {\n\tName:&'static str,\n}\n\nfn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Path_Module.rs",

		"#[cfg(test)]\n#[path = \"Custom/Cases.rs\"]\nmod Cases;\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Custom/Cases.rs",

		"fn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Same_Line.rs",

		"#[cfg(test)] mod Inline {\n\tfn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n}\n\n#[test] fn Direct() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n\n#[cfg(test)] // fixture comment\nfn Commented() -> PathBuf {\n\tstd::env::temp_dir().join(\"dirty\")\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Include_Module.rs",

		"#[cfg(test)]\nmod Tests {\n\tinclude!(\"Included/Dirty.rs\");\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Included/Dirty.rs",

		"fn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Test_Mod_Module.rs",

		"#[cfg(test)]\nmod Tests {\n\tmod Nested;\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Nested.rs",

		"struct Environment_Guard {\n\tName:&'static str,\n}\n\nfn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Nested_Cases/Tests.rs",

		"mod Child;\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Leaf/Source/Nested_Cases/Child.rs",

		"fn Dirty() -> PathBuf { std::env::temp_dir().join(\"dirty\") }\n",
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

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-duplicate-test-guards")

				&& Each.contains("Element/Maintain/Test/Dirty.rs")

				&& Each.contains("Environment_Guard")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-duplicate-test-guards") && Each.contains("struct Temp {")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-duplicate-test-guards") && Each.contains("fn Write(")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("std::env::temp_dir")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Exchange/Test/Dirty.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Mountain/Test/Dirty.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-duplicate-test-guards")

				&& Each.contains("Element/Water/Core/Test/Dirty.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Water/Core/Test/Dirty.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-duplicate-test-guards")

				&& Each.contains("Element/Maintain/ValidateModel/Test/Dirty.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/ValidateModel/Test/Dirty.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-duplicate-test-guards")

				&& Each.contains("Element/Maintain/Dependency/Test/Dirty.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Dependency/Test/Dirty.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Water/Shock/Test/Dirty.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-duplicate-test-guards")

				&& Each.contains("Element/Maintain/Leaf/Source/Tests.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Tests.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-duplicate-test-guards")

				&& Each.contains("Element/Maintain/Leaf/Source/Inline.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Inline.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-duplicate-test-guards")

				&& Each.contains("Element/Maintain/Leaf/Source/Nested/Tests.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Nested/Tests.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Nested/Test/Dirty.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Helper.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Attribute.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Public.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-duplicate-test-guards")

				&& Each.contains("Element/Maintain/Leaf/Source/Single.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Single.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Async.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/String.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Raw.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Direct.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Tests/Dirty.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Multiline.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Chars.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-duplicate-test-guards")

				&& Each.contains("Element/Maintain/Leaf/Source/Fixtures.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Fixtures.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Custom/Cases.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Same_Line.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Included/Dirty.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-duplicate-test-guards")

				&& Each.contains("Element/Maintain/Leaf/Source/Nested.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Nested.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-ad-hoc-test-scratch-roots")

				&& Each.contains("Element/Maintain/Leaf/Source/Nested_Cases/Child.rs")
		}),

		"{Errors:?}"
	);

	let Clean = Scratch("duplicate-guard-clean");

	Write_Fixture(
		&Clean,

		"Element/Sample/Test/Clean.rs",

		"use TestSupport::{Environment, Serial};\n\nfn Fixture(Root:&Path) {\n\tlet _Cache = Environment::Cache::Fn(Root, true);\n\tlet _Serial = Serial::Fn();\n\tlet _ = TestSupport::Scratch::Write::Fn(Root, \"a\", \"b\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Exchange/Test/Clean.rs",

		"use TestSupport::Scratch;\n\nfn Fixture(Root:&Path) {\n\tlet _ = Scratch::Dir::Fn(\"clean\", \"tree\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Mountain/Test/Clean.rs",

		"use TestSupport::Scratch;\n\nfn Fixture(Root:&Path) {\n\tlet _ = Scratch::Dir::Fn(\"clean\", \"tree\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Water/Core/Test/Clean.rs",

		"use TestSupport::Scratch;\n\nfn Fixture(Root:&Path) {\n\tlet _ = Scratch::Dir::Fn(\"clean\", \"tree\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/ValidateModel/Test/Clean.rs",

		"use TestSupport::Scratch;\n\nfn Fixture(Root:&Path) {\n\tlet _ = Scratch::Dir::Fn(\"clean\", \"tree\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/ServiceGraph/Test/Clean.rs",

		"use TestSupport::Scratch;\n\nfn Fixture(Root:&Path) {\n\tlet _ = Scratch::Dir::Fn(\"clean\", \"tree\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Tests.rs",

		"fn Clean(Root:&Path) {\n\tlet _ = TestSupport::Scratch::Temp::Fn(\"clean\", \"tree\");\n\tlet _ = TestSupport::Scratch::Write::Fn(Root, \"a\", \"b\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Production.rs",

		"static SERIAL:Mutex<()> = Mutex::new(());\n\nfn Production() -> PathBuf { std::env::temp_dir().join(\"x\") }\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Nested/Tests.rs",

		"fn Clean(Root:&Path) {\n\tlet _ = TestSupport::Scratch::Temp::Fn(\"clean\", \"nested\");\n\tlet _ = TestSupport::Scratch::Write::Fn(Root, \"a\", \"b\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Nested/Test/Clean.rs",

		"fn Clean(Root:&Path) {\n\tlet _ = TestSupport::Scratch::Dir::Fn(\"clean\", \"nested\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Helper.rs",

		"#[cfg(test)]\nfn Helper(Root:&Path) {\n\tlet _ = TestSupport::Scratch::Write::Fn(Root, \"a\", \"b\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Attribute.rs",

		"#[cfg(test)]\n#[allow(dead_code)]\nfn Attribute(Root:&Path) {\n\tlet _ = TestSupport::Scratch::Dir::Fn(\"clean\", \"attr\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Public.rs",

		"#[cfg(test)]\npub mod Inline {\n\tfn Clean(Root:&Path) {\n\t\tlet _ = TestSupport::Scratch::Dir::Fn(\"clean\", \"public\");\n\t}\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Production_Helper.rs",

		"fn Production_Helper() -> PathBuf { std::env::temp_dir().join(\"x\") }\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Single.rs",

		"#[cfg(test)]\nfn Single(Root:&Path) { let _ = TestSupport::Scratch::Write::Fn(Root, \"a\", \"b\"); }\n\nstatic SERIAL:Mutex<()> = Mutex::new(());\n\nfn Production_Single() -> PathBuf { std::env::temp_dir().join(\"x\") }\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Async.rs",

		"#[cfg(test)]\n#[tokio::test]\nasync fn Async_Clean(Root:&Path) {\n\tlet _ = TestSupport::Scratch::Write::Fn(Root, \"a\", \"b\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/String.rs",

		"#[cfg(test)]\nmod Tests {\n\tconst Text:&str = \"{\";\n\n\tfn Clean(Root:&Path) {\n\t\tlet _ = TestSupport::Scratch::Dir::Fn(\"clean\", \"string\");\n\t}\n}\n\nfn Production_After() -> PathBuf {\n\tstd::env::temp_dir().join(\"x\")\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Raw.rs",

		"#[cfg(test)]\nmod Tests {\n\tconst Text:&str = r#\"{\"#;\n\n\tfn Clean(Root:&Path) {\n\t\tlet _ = TestSupport::Scratch::Dir::Fn(\"clean\", \"raw\");\n\t}\n}\n\nfn Production_After() -> PathBuf {\n\tstd::env::temp_dir().join(\"x\")\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Direct.rs",

		"#[test]\nfn Direct(Root:&Path) {\n\tlet _ = TestSupport::Scratch::Write::Fn(Root, \"a\", \"b\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Tests/Clean.rs",

		"fn Clean(Root:&Path) {\n\tlet _ = TestSupport::Scratch::Dir::Fn(\"clean\", \"tests\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Multiline.rs",

		"#[cfg(test)]\nfn Multiline(Root:&Path)\n{\n\tlet _ = TestSupport::Scratch::Write::Fn(Root, \"a\", \"b\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Chars.rs",

		"#[cfg(test)]\nmod Tests {\n\t/* { */\n\tfn Brace() -> char { '}' }\n\n\tfn Clean(Root:&Path) {\n\t\tlet _ = TestSupport::Scratch::Dir::Fn(\"clean\", \"chars\");\n\t}\n}\n\nfn Production_After() -> PathBuf {\n\tstd::env::temp_dir().join(\"x\")\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Module.rs",

		"#[cfg(test)]\nmod Fixtures;\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Fixtures.rs",

		"fn Clean(Root:&Path) {\n\tlet _ = TestSupport::Scratch::Dir::Fn(\"clean\", \"fixtures\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Path_Module.rs",

		"#[cfg(test)]\n#[path = \"Custom/Cases.rs\"]\nmod Cases;\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Custom/Cases.rs",

		"fn Clean(Root:&Path) {\n\tlet _ = TestSupport::Scratch::Dir::Fn(\"clean\", \"cases\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Production_Module.rs",

		"mod Production_Child;\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Production_Child.rs",

		"fn Production() -> PathBuf { std::env::temp_dir().join(\"x\") }\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Same_Line.rs",

		"#[cfg(test)] mod Inline {\n\tfn Clean(Root:&Path) {\n\t\tlet _ = TestSupport::Scratch::Dir::Fn(\"clean\", \"same-line\");\n\t}\n}\n\n#[test] fn Direct(Root:&Path) { let _ = TestSupport::Scratch::Write::Fn(Root, \"a\", \"b\"); }\n\n#[cfg(test)] // fixture comment\nfn Commented(Root:&Path) {\n\tlet _ = TestSupport::Scratch::Write::Fn(Root, \"a\", \"b\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Include_Module.rs",

		"#[cfg(test)]\nmod Tests {\n\tinclude!(\"Included/Clean.rs\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Included/Clean.rs",

		"fn Clean(Root:&Path) {\n\tlet _ = TestSupport::Scratch::Dir::Fn(\"clean\", \"included\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Production_Include.rs",

		"include!(\"Included/Production.rs\");\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Included/Production.rs",

		"fn Production() -> PathBuf { std::env::temp_dir().join(\"x\") }\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Test_Mod_Module.rs",

		"#[cfg(test)]\nmod Tests {\n\tmod Nested;\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Nested.rs",

		"fn Clean(Root:&Path) {\n\tlet _ = TestSupport::Scratch::Dir::Fn(\"clean\", \"nested-mod\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Nested_Cases/Tests.rs",

		"mod Child;\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Nested_Cases/Child.rs",

		"fn Clean(Root:&Path) {\n\tlet _ = TestSupport::Scratch::Dir::Fn(\"clean\", \"nested-cases\");\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Leaf/Source/Mixed_Module.rs",

		"mod Production_Child;\n\n#[cfg(test)]\nmod Tests {\n\tfn Clean(Root:&Path) {\n\t\tlet _ = TestSupport::Scratch::Dir::Fn(\"clean\", \"mixed\");\n\t}\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Sample/Source/Test/Inline.rs",

		"struct Environment_Guard {\n\tName:&'static str,\n}\n",
	);

	let Clean_Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Clean.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Clean_Outcome.Counts().Error, 0, "{:?}", Clean_Outcome.Results);

	assert!(Clean_Outcome.Results.iter().any(|Each| {
		Each.Level == Report::Level::Pass && Each.Check == "no-duplicate-test-guards"
	}));

	assert!(Clean_Outcome.Results.iter().any(|Each| {
		Each.Level == Report::Level::Pass && Each.Check == "no-ad-hoc-test-scratch-roots"
	}));

	TestSupport::Scratch::Clean::Fn(&Fixture);

	TestSupport::Scratch::Clean::Fn(&Clean);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
