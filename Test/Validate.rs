//! # Test::Validate: the Rust replacement for `Script/Validate/test/*.test.mjs`
//!
//! ## Contract
//!
//! - Extractor unit and property tests: `Strip_Comments` preserves byte length
//!   and newline count; `Mask_Strings` blanks literal contents; the
//!   `generate_handler!` token walk reads cfg-gated and unconditional commands;
//!   OXC extractors classify `import.meta.env` and `process.env` reads.
//! - Parser-backed extractor tests: generated descriptors parse with unique names,
//!   resolved bases and Route flags; the Rust/TS define tables agree row-for-row; the typed `Icon::Variant`
//!   resolver is exercised through its public enum instead of the retired
//!   source-text icon-key scanner.
//! - TOML tests: tables, dotted keys, inline tables and arrays parse; duplicate
//!   keys and malformed documents are refused; seeded random documents
//!   round-trip; repository manifests resolve their profile/pairing/alias rows and wiring invariants.
//! - Repository/report tests: `Diff_Sets`, `Sample`, `Line_At`, `Walk`,
//!   `Read_JSON`/`Write_JSON`, severity counts, strict-mode pass/fail and
//!   unknown `--Only` names.
//! - `MUST NOT` write to the repository: only the `Write_JSON` helper test
//!   writes, and only inside a temporary directory.
//!
//! ## Limits
//!
//! - Property generators are deterministic (Mulberry32) and seeded like the
//!   removed JavaScript tests; they are not a proof of parser equivalence.
//! - Current-tree validator runs belong to `Gate::Derivation`'s
//!   `ValidationHarnessCheck` (the whole `Validate::Registry::All` through
//!   `Validate::Run_Gated`); this target keeps the synthetic-fixture validator
//!   negatives and the parser/report unit tests.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::ValidateModel::{
	Options,
	Parse,
	Report,
	Repository,
};
use LibraryMaintain::Validate::{
	Check,
	Incremental,
	Select,
};

fn Root() -> std::path::PathBuf { Runtime::Root::Fn::Fn().expect("Land root") }

fn Default_Options() -> Options::ValidateModelOptionsRow {
	Options::ValidateModelOptionsRow { Root:Some(Root()), ..Options::ValidateModelOptionsRow::default() }
}

fn Read(Relative:&str) -> String {
	std::fs::read_to_string(Root().join(Relative))
		.expect("read repository file")
}

// ---------------------------------------------------------------------------
// Deterministic generators (Mulberry32, seeded)
// ---------------------------------------------------------------------------

fn Mulberry32(Seed:u32) -> impl FnMut() -> f64 {
	let mut State = Seed;

	move || {
		State = State.wrapping_add(0x6D2B79F5);

		let mut Value = State;

		Value = (Value ^ (Value >> 15)).wrapping_mul(Value | 1);

		Value ^=
			Value.wrapping_add((Value ^ (Value >> 7)).wrapping_mul(Value | 61));

		((Value ^ (Value >> 14)) as f64) / 4294967296.0
	}
}

fn RandomInt(Random:&mut dyn FnMut() -> f64, Min:usize, Max:usize) -> usize {
	Min + ((Random() * (Max - Min + 1) as f64) as usize).min(Max - Min)
}

fn RandomWord(
	Random:&mut dyn FnMut() -> f64,
	Length:usize,
	Alphabet:&str,
) -> String {
	let Letters:Vec<char> = Alphabet.chars().collect();

	let mut Out = String::new();

	for _ in 0..Length {
		Out.push(Letters[RandomInt(Random, 0, Letters.len() - 1)]);
	}

	Out
}

fn RandomTrickyString(Random:&mut dyn FnMut() -> f64) -> String {
	let Pieces = [
		"plain",
		"with space",
		"hash # inside",
		"bracket [ and ]",
		"quote \" inside",
		"single ' inside",
		"backslash \\ inside",
		"line\nbreak",
		"tab\there",
		"unicode é ☃",
		"",
	];

	let Count = RandomInt(Random, 1, 4);

	let mut Out = String::new();

	for _ in 0..Count {
		Out.push_str(Pieces[RandomInt(Random, 0, Pieces.len() - 1)]);
	}

	Out
}

// ---------------------------------------------------------------------------
// Lexical helpers
// ---------------------------------------------------------------------------

#[test]
fn strip_comments_blanks_comments_keeps_strings_length_and_newlines() {

	let Source = [
		"const URL = \"http://example.test/#not-a-comment\"; // real comment",

		"/* block",

		"   comment */ const Keep = 1;",

		"<!-- html comment -->",

		"const Template = `line // not comment`;",
	]
	.join("\n");

	let Stripped = Parse::Strip_Comments(&Source);

	assert_eq!(Stripped.len(), Source.len());

	assert_eq!(Stripped.matches('\n').count(), Source.matches('\n').count());

	assert!(Stripped.contains("http://example.test/#not-a-comment"));

	assert!(Stripped.contains("`line // not comment`"));

	assert!(!Stripped.contains("real comment"));

	assert!(!Stripped.contains("block"));

	assert!(!Stripped.contains("html comment"));

	assert!(Stripped.contains("const Keep = 1;"));
}

#[test]
fn property_strip_comments_preserves_length_and_newline_count() {

	let mut Random = Mulberry32(0x51C0DE);

	for _ in 0..300 {
		let mut Parts:Vec<String> = Vec::new();

		for _ in 0..RandomInt(&mut Random, 1, 12) {
			match RandomInt(&mut Random, 0, 5) {
				0 => {
					Parts.push(format!(
						"// {}",

						RandomWord(
							&mut Random,

							8,

							"abcdefghijklmnopqrstuvwxyz"
						)
					))
				},

				1 => {
					Parts.push(format!(
						"/* {} */",

						RandomWord(
							&mut Random,

							5,

							"abcdefghijklmnopqrstuvwxyz"
						)
					))
				},

				2 => {
					Parts.push(format!(
						"\"{}//{}\"",

						RandomWord(
							&mut Random,

							5,

							"abcdefghijklmnopqrstuvwxyz"
						),

						RandomWord(
							&mut Random,

							3,

							"abcdefghijklmnopqrstuvwxyz"
						)
					))
				},

				3 => Parts.push(String::from("'abc/*x*/'")),

				4 => Parts.push(String::from("<!-- c -->")),

				_ => {
					Parts.push(RandomWord(
						&mut Random,

						6,

						"abcdefghijklmnopqrstuvwxyz",
					))
				},
			}
		}

		let Source = Parts.join("\n");

		let Stripped = Parse::Strip_Comments(&Source);

		assert_eq!(Stripped.len(), Source.len());

		assert_eq!(
			Stripped.matches('\n').count(),

			Source.matches('\n').count()
		);
	}
}

#[test]
fn mask_strings_blanks_string_contents_but_keeps_identifiers_and_quotes() {

	let Source =
		"globalThis.__LandTiers; const Message = \"globalThis.__LandTiers\";";

	let Masked = Parse::Mask_Strings(Source);

	assert_eq!(Masked.len(), Source.len());

	assert_eq!(Masked.matches("__LandTiers").count(), 1);

	assert!(Masked.starts_with("globalThis.__LandTiers"));
}

// ---------------------------------------------------------------------------
// Extractors
// ---------------------------------------------------------------------------

#[test]
fn extract_generate_handler_reads_cfg_gated_and_unconditional_commands() {

	let Source = [
		"fn Build() {",

		"\tlet _ = tauri::generate_handler![",

		"\t\tcrate::Binary::Host::Tray::SwitchTrayIcon::SwitchTrayIcon,",

		"",

		"\t\tcrate::Binary::IPC::Message::InvokeCommand::MountainIPCInvoke,",

		"",

		"\t\t#[cfg(feature = \"DebugREPL\")]",

		"\t\tcrate::Binary::Host::DebugREPL::ResultCommand::DebugREPLResult,",

		"",

		"\t\t#[cfg(feature = \"MistDNS\")]",

		"\t\tcrate::Binary::Build::Support::DNSCommands::Command::Server::dns_get_server_info,",

		"\t];",

		"}",
	]
	.join("\n");

	let Handler = Parse::Extract_Generate_Handler(&Source)
		.expect("syn parses")
		.expect("handler present");

	let Pairs:Vec<(String, Option<String>)> = Handler
		.Entries
		.iter()
		.map(|Each| (Each.Name.clone(), Each.Cfg.clone()))
		.collect();

	assert_eq!(
		Pairs,

		vec![
			(String::from("SwitchTrayIcon"), None),

			(String::from("MountainIPCInvoke"), None),

			(
				String::from("DebugREPLResult"),

				Some(String::from("feature:DebugREPL"))
			),

			(
				String::from("dns_get_server_info"),

				Some(String::from("feature:MistDNS"))
			),
		]
	);
}

#[test]
fn extract_generate_handler_returns_none_without_a_handler_block() {

	assert!(
		Parse::Extract_Generate_Handler("fn Main() {}")
			.expect("syn parses")
			.is_none()
	);
}

#[test]
fn property_random_blank_lines_and_comments_do_not_change_the_handler_list() {

	let mut Random = Mulberry32(0x4A11D);

	for _ in 0..100 {
		let Count = RandomInt(&mut Random, 1, 6);

		let Names:Vec<String> =
			(0..Count).map(|Index| format!("Command{Index}")).collect();

		let mut Lines:Vec<String> = vec![
			String::from("fn Build() {"),

			String::from("tauri::generate_handler!["),
		];

		for (Index, Name) in Names.iter().enumerate() {
			if Index % 2 == 1 {
				Lines.push(String::from("#[cfg(feature = \"SomeFeature\")]"));
			}

			if Random() > 0.5 {
				Lines.push(String::new());
			}

			if Random() > 0.7 {
				Lines.push(format!(
					"// {}",

					RandomWord(&mut Random, 6, "abcdefghijklmnopqrstuvwxyz")
				));
			}

			Lines.push(format!("crate::Some::Path::{Name},"));
		}

		Lines.push(String::from("];"));

		Lines.push(String::from("}"));

		let Handler = Parse::Extract_Generate_Handler(&Lines.join("\n"))
			.expect("syn parses")
			.expect("handler present");

		let Observed:Vec<String> =
			Handler.Entries.iter().map(|Each| Each.Name.clone()).collect();

		assert_eq!(Observed, Names);
	}
}

#[test]
fn split_csv_trims_and_drops_empty_items() {

	assert_eq!(Parse::Split_Csv(" A, B ,,C "), vec!["A", "B", "C"]);

	assert!(Parse::Split_Csv("").is_empty());
}

#[test]
fn generated_descriptors_parse_with_unique_names_resolved_bases_and_route_features() {

	let Entries = Parse::Extract_Descriptor_Entries(&Read(
		".config/land/generated/Profile_Descriptors.rs",
	))
	.expect("syn parses descriptors");

	assert!(!Entries.is_empty(), "descriptor table is non-empty");

	let Unique:BBTreeSet<&str> =
		Entries.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Unique.len(), Entries.len(), "descriptor names are unique");

	for Entry in &Entries {
		assert!(!Entry.Name.is_empty(), "descriptor name is non-empty");

		if let Some(Base) = Entry.Base.as_deref() {
			assert!(
				Unique.contains(Base),

				"{}: base {Base} must resolve to a declared descriptor",

				Entry.Name
			);
		}

		for Feature in &Entry.Features {
			assert!(!Feature.is_empty(), "{}: feature name is non-empty", Entry.Name);
		}

		for Route in &Entry.Route_Features {
			assert!(
				Route.starts_with("Route"),

				"{}: route feature {Route} must be a Route flag",

				Entry.Name
			);
		}

		let Rest_Reactor = Entry.Reactor == Some(true)

			&& matches!(Entry.Shell.as_deref(), Some("Browser" | "Node"));

		assert_eq!(
			Entry.Features.iter().any(|Each| Each == "RestReactorBuild"),

			Rest_Reactor,

			"{}: RestReactorBuild is selected exactly by Rest-kind Reactor profiles",

			Entry.Name
		);
	}
}

#[test]
fn icon_variant_derivation_follows_of_environment_precedence() {

	let mut Keys:Vec<String> = ::Icon::Variant::IconVariant::All
		.iter()
		.map(|Each| Each.Key().to_string())
		.collect();

	Keys.sort();

	assert_eq!(
		Keys,

		vec![
			"bundled",

			"default",

			"embedded",

			"full",

			"nodefirst",

			"reactor",

			"rustonly"
		]
	);

	for Variant in ::Icon::Variant::IconVariant::All {
		assert_eq!(
			::Icon::Variant::IconVariant::From_Key(Variant.Key()),

			Some(*Variant)
		);
	}

	let Base:BBTreeMap<String, String> =
		[("LandPreset", "Sidecar"), ("Pack", ""), ("Variant", "Mountain")]
			.into_iter()
			.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
			.collect();

	let Derive = |Environment:&BBTreeMap<String, String>| {
		::Icon::Variant::IconVariant::Of_Environment(Environment).Key()
	};

	assert_eq!(Derive(&Base), "rustonly");

	let Mutate = |Key:&str, Value:&str| {
		let mut Environment = Base.clone();

		Environment.insert(Key.to_string(), Value.to_string());

		Environment
	};

	assert_eq!(Derive(&Mutate("IconVariant", "reactor")), "reactor");

	assert_eq!(
		Derive(&Mutate("CargoFeatures", "ReactorBackend,RouteWindow")),

		"reactor"
	);

	assert_eq!(Derive(&Mutate("CargoFeatures", "RestReactorBuild")), "reactor");

	assert_eq!(Derive(&Mutate("LandPreset", "Minimal")), "embedded");

	assert_eq!(Derive(&Mutate("LandPreset", "Embedded")), "embedded");

	assert_eq!(Derive(&Mutate("Pack", "workbench")), "bundled");

	assert_eq!(Derive(&Mutate("Variant", "Bundled/Sessions")), "bundled");

	assert_eq!(Derive(&Mutate("Variant", "Node")), "nodefirst");

	assert_eq!(Derive(&Mutate("Variant", "Electron")), "full");

	assert_eq!(Derive(&Mutate("Variant", "Other")), "default");
}

#[test]
fn runtime_rust_hits_extract_use_trees_calls_and_nested_paths() {

	let Hits = Parse::Extract_Runtime_Rust_Hits(
		r#"use Rest::Transpile::Helper;
use Syntactic::Parse;

fn Sample() {
	Script::Bind("x");
	let _ = Rest::Transpile("y");
	let _ = Syntactic::Parse::Fn("z");
	let _ = Outer(Script::Bind("nested"));
	let _: Option<Syntactic::Parse::Node> = None;
}
"#,
	)
	.expect("syn parses runtime rust source");

	let Observed:Vec<(String, usize)> =
		Hits.into_iter().map(|Each| (Each.ID, Each.Line)).collect();

	assert_eq!(
		Observed,

		vec![
			(String::from("Rest::Transpile call"), 1),

			(String::from("Syntactic/Style/Eliminate/oxc/tsrs call"), 2),

			(String::from("Script::Bind call"), 6),

			(String::from("Rest::Transpile call"), 7),

			(String::from("Syntactic/Style/Eliminate/oxc/tsrs call"), 8),

			(String::from("Script::Bind call"), 9),

			(String::from("Syntactic/Style/Eliminate/oxc/tsrs call"), 10),
		]
	);
}

#[test]
fn runtime_rust_hits_ignore_value_bindings_named_like_parser_crates() {

	let Hits = Parse::Extract_Runtime_Rust_Hits(
		r#"use Theme::StyleOf;

struct LocalStyle { Foreground: u32 }

fn Sample(Scope: u8, Style: LocalStyle) {
	let Style = StyleOf(Scope);
	let _ = Style.Foreground;
	let _ = Style.FontStyle;
	let Syntactic = LocalStyle { Foreground: 0 };
	let _ = Syntactic.Foreground;
	let _ = Syntactic::Parse::Fn("real parser call");
}
"#,
	)
	.expect("syn parses runtime rust source");

	let Observed:Vec<(String, usize)> =
		Hits.into_iter().map(|Each| (Each.ID, Each.Line)).collect();

	assert_eq!(
		Observed,

		vec![(String::from("Syntactic/Style/Eliminate/oxc/tsrs call"), 11)]
	);
}

#[test]
fn tauri_plugins_extract_expression_and_type_paths() {

	assert_eq!(
		Parse::Extract_Tauri_Plugins(
			r#"fn Sample() {
	let _ = tauri_plugin_fs::read();
	let _: Option<tauri_plugin_shell::Shell> = None;
	tauri_plugin_dialog::Dialog::new();
}
"#
		)
		.expect("syn parses tauri plugin source")
		.into_iter()
		.collect::<Vec<String>>(),

		vec![
			String::from("tauri-plugin-dialog"),

			String::from("tauri-plugin-fs"),

			String::from("tauri-plugin-shell"),
		]
	);
}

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

#[test]
fn extract_process_environment_finds_process_environment_reads() {

	assert_eq!(
		Parse::Extract_Process_Environment(
			"process.env.A; notprocess.env; process.env;",

			"Sample.ts",
		)
		.expect("OXC parses")
		.len(),

		2
	);
}

#[test]
fn shared_define_tables_agree_between_rust_source_and_generated_ts_mirror() {

	let Rust_Entries = Parse::Extract_Rust_Define_Table(
		&Read(
			"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
		),

		"Table.rs",
	)
	.expect("syn parses Rust table");

	let Ts_Entries = Parse::Extract_Define_Table(&Read(
		"Element/Wind/Source/Configuration/Defines.ts",
	))
	.expect("OXC parses Defines.ts");

	assert!(!Rust_Entries.is_empty(), "Rust define table is non-empty");

	assert!(!Ts_Entries.is_empty(), "TS define table is non-empty");

	let Rust_Map:BBTreeMap<&str, &Parse::Define_Row> =
		Rust_Entries.iter().map(|Each| (Each.Define.as_str(), Each)).collect();

	for Entry in &Ts_Entries {
		let Rust_Row = Rust_Map
			.get(Entry.Define.as_str())
			.unwrap_or_else(|| panic!("define {} missing from Rust table", Entry.Define));

		assert_eq!(Rust_Row.Environment, Entry.Environment, "{}", Entry.Define);

		assert_eq!(Rust_Row.Default, Entry.Default, "{}", Entry.Define);

		assert_eq!(Rust_Row.Kind, Entry.Kind, "{}", Entry.Define);
	}

	for Entry in &Rust_Entries {
		assert!(
			Ts_Entries.iter().any(|Each| Each.Define == Entry.Define),

			"define {} missing from TS mirror",

			Entry.Define
		);
	}
}

// ---------------------------------------------------------------------------
// TOML
// ---------------------------------------------------------------------------

#[test]
fn parses_tables_dotted_keys_inline_tables_and_arrays() {

	let Parsed = Parse::TOML(
		&[
			"# comment",

			"version = 1",

			"",

			"[pair.alpha]",

			"cargo_profile = \"dev\"",

			"",

			"[alias]",

			"land-alpha = \"--config x build -p Mountain --features A,B\"",

			"",

			"[dependencies]",

			"Alpha = { workspace = true, features = [\"A\", \"B\"], default-features = false }",

			"target.'cfg(windows)'.dependencies = { Beta = { path = \"../Beta\" } }",

			"",

			"[[permission]]",

			"identifier = \"allow-x\"",

			"commands.allow = [",

			"\t\"One\", # trailing comment",

			"\t\"Two\",",

			"]",

			"",

			"[[permission]]",

			"identifier = \"allow-y\"",

			"commands.allow = [\"Three\"]",
		]
		.join("\n"),

		"sample.toml",
	)
	.expect("valid TOML");

	assert_eq!(
		Parsed.get("version").and_then(toml::Value::as_integer),

		Some(1)
	);

	assert_eq!(
		Parse::Get_Path(&Parsed, &["pair", "alpha", "cargo_profile"])
			.and_then(toml::Value::as_str),

		Some("dev")
	);

	assert_eq!(
		Parse::Get_Path(&Parsed, &["alias", "land-alpha"])
			.and_then(toml::Value::as_str),

		Some("--config x build -p Mountain --features A,B")
	);

	assert_eq!(
		Parse::Get_Path(
			&Parsed,

			&["dependencies", "Alpha", "default-features"]
		)
		.and_then(toml::Value::as_bool),

		Some(false)
	);

	assert_eq!(
		Parse::Get_Path(
			&Parsed,

			&[
				"dependencies",

				"target",

				"cfg(windows)",

				"dependencies",

				"Beta",

				"path"
			]
		)
		.and_then(toml::Value::as_str),

		Some("../Beta")
	);

	let Permissions = Parsed
		.get("permission")
		.and_then(toml::Value::as_array)
		.expect("array of tables");

	assert_eq!(Permissions.len(), 2);

	let First_Allow = Parse::Get_Path(&Permissions[0], &["commands", "allow"])
		.and_then(toml::Value::as_array)
		.expect("allow list");

	let First_Allow:Vec<&str> =
		First_Allow.iter().filter_map(toml::Value::as_str).collect();

	assert_eq!(First_Allow, vec!["One", "Two"]);
}

#[test]
fn duplicate_keys_and_malformed_documents_are_refused() {

	let Duplicate =
		Parse::TOML("[alias]\nland-a = \"x\"\nland-a = \"y\"\n", "dup.toml")
			.expect_err("duplicate key refused");

	assert!(Duplicate.to_lowercase().contains("duplicate key"), "{Duplicate}");

	assert!(
		Parse::TOML("[pair.a]\nx = \"1\"\n[pair.a]\nx = \"2\"\n", "dup.toml")
			.is_err()
	);

	for Source in [
		"[unterminated\n",

		"key = \"unterminated\n",

		"key without equals\n",

		"key = [1, 2\n",

		"key = \"value\" trailing\n",

		"key = { a = 1\n",
	] {
		assert!(Parse::TOML(Source, "bad.toml").is_err(), "{Source}");
	}
}

fn Escape_Basic(Value:&str) -> String {

	let Escaped = Value
		.replace('\\', "\\\\")
		.replace('"', "\\\"")
		.replace('\n', "\\n")
		.replace('\r', "\\r")
		.replace('\t', "\\t");

	format!("\"{Escaped}\"")
}

#[test]
fn property_seeded_random_documents_round_trip_through_the_toml_parser() {

	for Seed in [0x1u32, 0xC0FFEE, 0x5EED, 0xDEADBEEF, 0x12345678] {
		let mut Random = Mulberry32(Seed);

		for _ in 0..60 {
			let Table_Count = RandomInt(&mut Random, 1, 4);

			let mut Lines:Vec<String> = Vec::new();

			let mut Expected:Vec<(String, Vec<(String, toml::Value)>)> =
				Vec::new();

			for Table_Index in 0..Table_Count {
				let Table_Name = format!("table_{Table_Index}");

				Lines.push(format!("[{Table_Name}]"));

				let Key_Count = RandomInt(&mut Random, 1, 5);

				let mut Rows:Vec<(String, toml::Value)> = Vec::new();

				for Key_Index in 0..Key_Count {
					let Key = format!(
						"{}_{Key_Index}",

						RandomWord(
							&mut Random,

							3,

							"abcdefghijklmnopqrstuvwxyz"
						)
					);

					let Value = match RandomInt(&mut Random, 0, 4) {
						0 => {
							let Text = RandomTrickyString(&mut Random);

							Lines.push(format!(
								"{Key} = {}",

								Escape_Basic(&Text)
							));

							toml::Value::String(Text)
						},

						1 => {
							let Number =
								(RandomInt(&mut Random, 0, 2000) as i64) - 1000;

							Lines.push(format!("{Key} = {Number}"));

							toml::Value::Integer(Number)
						},

						2 => {
							let Flag = Random() > 0.5;

							Lines.push(format!("{Key} = {Flag}"));

							toml::Value::Boolean(Flag)
						},

						3 => {
							let Count = RandomInt(&mut Random, 0, 4);

							let Items:Vec<String> = (0..Count)
								.map(|_| RandomTrickyString(&mut Random))
								.collect();

							Lines.push(format!(
								"{Key} = [{}]",

								Items
									.iter()
									.map(|Each| Escape_Basic(Each))
									.collect::<Vec<String>>()
									.join(", ")
							));

							toml::Value::Array(
								Items
									.into_iter()
									.map(toml::Value::String)
									.collect(),
							)
						},

						_ => {
							let Count = RandomInt(&mut Random, 0, 4);

							let Items:Vec<i64> = (0..Count)
								.map(|_| {
									(RandomInt(&mut Random, 0, 100) as i64) - 50
								})
								.collect();

							Lines.push(format!(
								"{Key} = [{}]",

								Items
									.iter()
									.map(i64::to_string)
									.collect::<Vec<String>>()
									.join(", ")
							));

							toml::Value::Array(
								Items
									.into_iter()
									.map(toml::Value::Integer)
									.collect(),
							)
						},
					};

					Rows.push((Key, Value));
				}

				Expected.push((Table_Name, Rows));
			}

			let Text = format!("{}\n", Lines.join("\n"));

			let Parsed = Parse::TOML(&Text, &format!("seed {Seed}"))
				.expect("round-trip parses");

			for (Table_Name, Rows) in &Expected {
				let Table = Parsed
					.get(Table_Name)
					.and_then(toml::Value::as_table)
					.expect("table");

				for (Key, Value) in Rows {
					assert_eq!(
						Table.get(Key),

						Some(Value),

						"{Table_Name}.{Key}\n{Text}"
					);
				}
			}
		}
	}
}

#[test]
fn property_comment_stripping_never_changes_strings_containing_hash_or_bracket()

{

	let mut Random = Mulberry32(0xABCDEF);

	for _ in 0..200 {
		let Key = RandomWord(&mut Random, 4, "abcdefghijklmnopqrstuvwxyz");

		let Value = RandomTrickyString(&mut Random);

		let Text = format!(
			"# leading comment\n[table]\n{Key} = {} # trailing\n",

			Escape_Basic(&Value)
		);

		assert_eq!(
			Parse::TOML(&Text, "comment.toml")
				.expect("valid TOML")
				.get("table")
				.and_then(|Each| Each.get(&Key))
				.and_then(toml::Value::as_str),

			Some(Value.as_str())
		);
	}
}

#[test]
fn repository_manifests_parse_with_the_expected_shapes() {

	let Profiles =
		Parse::TOML(&Read(".config/land/profiles.toml"), "profiles.toml")
			.expect("profiles");

	let Pairs = Profiles
		.get("pair")
		.and_then(toml::Value::as_table)
		.expect("pair table");

	assert!(!Pairs.is_empty(), "profiles pair table is non-empty");

	assert!(Pairs.values().all(|Each| {
		matches!(
			Each.get("cargo_profile").and_then(toml::Value::as_str),

			Some("dev" | "release")
		)
	}));

	let Pairings = Parse::TOML(
		&Read(".config/land/generated/pairings.toml"),

		"pairings.toml",
	)
	.expect("pairings");

	let Pairing_Rows = Pairings
		.get("pair")
		.and_then(toml::Value::as_table)
		.expect("pair table");

	assert!(!Pairing_Rows.is_empty(), "pairings table is non-empty");

	for Profile in Pairs.keys() {
		assert!(
			Pairing_Rows.contains_key(Profile),

			"pairing missing base profile {Profile}"
		);

		let Reactor_Key = format!("{Profile}-reactor");

		assert!(
			Pairing_Rows.contains_key(&Reactor_Key),

			"pairing missing reactor profile {Reactor_Key}"
		);
	}

	for Key in Pairing_Rows.keys() {
		let Base = Key.strip_suffix("-reactor").unwrap_or(Key.as_str());

		assert!(
			Pairs.contains_key(Base),

			"pairing {Key} must resolve to a declared profile"
		);
	}

	let Aliases = Parse::TOML(
		&Read(".config/land/generated/aliases.toml"),

		"aliases.toml",
	)
	.expect("aliases");

	let Alias_Rows = Aliases
		.get("alias")
		.and_then(toml::Value::as_table)
		.expect("alias table");

	assert!(!Alias_Rows.is_empty(), "aliases table is non-empty");

	assert!(Alias_Rows.keys().all(|Each| !Each.is_empty()));

	let Permissions = Parse::TOML(
		&Read("Element/Mountain/permissions/default.toml"),

		"permissions/default.toml",
	)
	.expect("permissions");

	let Permission_Rows = Permissions
		.get("permission")
		.and_then(toml::Value::as_array)
		.expect("permission array");

	assert!(
		Parse::Get_Path(&Permission_Rows[0], &["commands", "allow"])
			.and_then(toml::Value::as_array)
			.expect("allow list")
			.iter()
			.filter_map(toml::Value::as_str)
			.any(|Each| Each == "MountainIPCInvoke")
	);

	let Mountain = Parse::TOML(
		&Read("Element/Mountain/Cargo.toml"),

		"Element/Mountain/Cargo.toml",
	)
	.expect("mountain manifest");

	assert!(
		Parse::Get_Path(&Mountain, &["features", "ReactorBackend"])
			.and_then(toml::Value::as_array)
			.expect("ReactorBackend feature")
			.iter()
			.filter_map(toml::Value::as_str)
			.any(|Each| Each == "ReactorTerminal")
	);

	assert!(
		Parse::Get_Path(&Mountain, &["dependencies", "tauri", "features"])
			.and_then(toml::Value::as_array)
			.is_some()
	);

	assert_eq!(
		Parse::Get_Path(
			&Mountain,

			&["dependencies", "tauri", "default-features"]
		)
		.and_then(toml::Value::as_bool),

		Some(false)
	);

	assert!(
		Parse::Get_Path(&Mountain, &["build-dependencies", "MountainComposition"])
			.is_some(),

		"Mountain build script must depend on the MountainComposition leaf"
	);

	assert!(
		Parse::Get_Path(&Mountain, &["build-dependencies", "Maintain"])
			.is_none(),

		"Mountain build script must not depend on Maintain"
	);

	assert!(
		Parse::Get_Path(&Mountain, &["build-dependencies", "Rest"])
			.is_none(),

		"Mountain build script must not depend on Rest"
	);
}

// ---------------------------------------------------------------------------
// Repository helpers and report
// ---------------------------------------------------------------------------

#[test]
fn diff_sets_reports_sorted_missing_and_extra() {

	let Expected =
		vec![String::from("b"), String::from("a"), String::from("c")];

	let Actual = vec![String::from("c"), String::from("d")];

	let Diff = Repository::Diff_Sets(&Expected, &Actual);

	assert_eq!(Diff.Missing, vec![String::from("a"), String::from("b")]);

	assert_eq!(Diff.Extra, vec![String::from("d")]);
}

#[test]
fn sample_bounds_the_number_of_shown_items() {

	let Items = vec![
		String::from("a"),

		String::from("b"),

		String::from("c"),

		String::from("d"),
	];

	assert_eq!(Repository::Sample(&Items, 2), "a; b; … (+2 more)");

	assert_eq!(Repository::Sample(&Items[..1], 2), "a");
}

#[test]
fn line_at_maps_offsets_to_one_based_lines() {

	let Text = "one\ntwo\nthree";

	assert_eq!(Repository::Line_At(Text, 0), 1);

	assert_eq!(Repository::Line_At(Text, 4), 2);

	assert_eq!(Repository::Line_At(Text, Text.len()), 3);
}

#[test]
fn walk_applies_ignore_directories_extensions_and_ignore_predicate() {

	let Root = TestSupport::Scratch::Dir::Fn("land-validate", "walk");

	let Cleanup = || {
		let _ = std::fs::remove_dir_all(&Root);
	};

	Cleanup();

	std::fs::create_dir_all(Root.join("Source/Nested")).expect("mkdir");

	std::fs::create_dir_all(Root.join("Target")).expect("mkdir");

	std::fs::write(Root.join("Source/Keep.rs"), "fn main() {}").expect("write");

	std::fs::write(Root.join("Source/Nested/Tests.rs"), "").expect("write");

	std::fs::write(Root.join("Source/Nested/Also.rs"), "").expect("write");

	std::fs::write(Root.join("Source/Skip.ts"), "").expect("write");

	std::fs::write(Root.join("Target/Ignored.rs"), "").expect("write");

	let Ignore = |Name:&str| Name == "Tests.rs";

	let Walk_Options = Repository::Walk_Options {
		Extensions:Some(&[".rs"]),

		Ignore_Directories:&["Target"],

		Ignore_File:Some(&Ignore),

		Max_Bytes:None,
	};

	let Found:Vec<String> =
		Repository::Walk(&Root.join("Source"), &Walk_Options)
			.iter()
			.map(|Each| Repository::Relative_To(&Root, Each))
			.collect();

	Cleanup();

	let mut Sorted = Found;

	Sorted.sort();

	assert_eq!(
		Sorted,

		vec![
			String::from("Source/Keep.rs"),

			String::from("Source/Nested/Also.rs")
		]
	);
}

#[test]
fn read_json_and_write_json_round_trip_and_report_parse_errors() {

	let Root = TestSupport::Scratch::Dir::Fn("land-validate", "json");

	let Path = Root.join("Manifest.json");

	let Value = serde_json::json!({ "A": 1, "B": ["x"] });

	Repository::Write_JSON(&Path, &Value).expect("write json");

	assert_eq!(Repository::Read_JSON(&Path).expect("read json"), Value);

	std::fs::write(&Path, "{ not json").expect("write invalid");

	assert!(Repository::Read_JSON(&Path).is_err());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn report_severities_summarise_and_strict_mode_only_affects_passing() {

	let mut Report = Report::Report::New("demo");

	Report.Pass("ok", "");

	Report.Warn("debt", "detail");

	Report.Error("bad", "");

	let Counts = Report.Counts();

	assert_eq!(Counts.Error, 1);

	assert_eq!(Counts.Pass, 1);

	assert_eq!(Counts.Warning, 1);

	assert_eq!(Counts.Info, 0);

	assert!(!Report.Ok(false));

	assert!(!Report.Ok(true));

	let mut Clean = Report::Report::New("clean");

	Clean.Pass("ok", "");

	Clean.Warn("debt", "");

	assert!(Clean.Ok(false));

	assert!(!Clean.Ok(true));
}

#[test]
fn only_names_split_trim_and_drop_empty_entries() {

	let Options = Options::ValidateModelOptionsRow {
		Only:Some(vec![
			String::from(" derivations "),

			String::from("defines"),

			String::new(),
		]),
		..Options::ValidateModelOptionsRow::default()
	};

	assert_eq!(
		Options.Only_Names(),

		Some(vec![String::from("derivations"), String::from("defines")])
	);

	assert!(Options::ValidateModelOptionsRow::default().Only_Names().is_none());
}

#[test]
fn run_reports_unknown_validator_names_as_errors() {

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Root()),

		Only:Some(vec![String::from("does-not-exist")]),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = LibraryMaintain::Validate::Run(&Options);

	let Errors:Vec<&Report::Result> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.collect();

	assert!(!Errors.is_empty());

	assert!(Errors.iter().any(|Each| {
		Each.Check.contains("unknown validator 'does-not-exist'")
	}));
}

// ---------------------------------------------------------------------------
// Legacy `.fcd` path regression guard
// ---------------------------------------------------------------------------

#[test]
fn fcd_scan_flags_authored_legacy_paths_and_ignores_generated_or_validator_owned_ones()

 {

	let Fixture = TestSupport::Scratch::Dir::Fn("land-validate", "fcd");

	let Cleanup = || {
		let _ = std::fs::remove_dir_all(&Fixture);
	};

	Cleanup();

	let Write = |Relative:&str, Content:&str| {
		let Path = Fixture.join(Relative);

		std::fs::create_dir_all(Path.parent().expect("parent")).expect("mkdir");

		std::fs::write(&Path, Content).expect("write");
	};

	Write("Element/Example/Source/Legacy.rs", "const Root:&str = \".fcd\";");

	Write(
		"Element/Example/Source/Current.rs",

		"const Root:&str = \".fiddee\";",
	);

	Write(
		"Element/Example/Source/Unrelated.ts",

		"const MIME = \".fcdt\"; const Hex = \"0x1.fcd9eep+38f\";",
	);

	Write("Documentation/GitHub/Guide.md", "Legacy data lives in ~/.fcd.");

	Write("Model/Changes.md", "Old path: ~/.fcd/cache");

	Write("README.md", "Old path: ~/.fcd");

	Write(
		"Element/Maintain/Documentation/Rust/Validate.md",

		"Guard mentions .fcd",
	);

	Write(
		"Element/Maintain/Configuration/Source/Validate/Check/Shared_Framework.rs",

		"const Forbidden = \".fcd\";",
	);

	Write("Element/Maintain/Test/Validate.rs", "const Forbidden = \".fcd\";");

	Write("Documentation/Rust/doc/generated.html", "<p>~/.fcd</p>");

	Write("Element/Example/Target/Generated.rs", "const Old = \".fcd\";");

	let Found = Check::Shared_Framework::Fcd_Hits(&Fixture);

	Cleanup();

	assert_eq!(
		Found,

		vec![
			String::from("Documentation/GitHub/Guide.md:1"),

			String::from("Element/Example/Source/Legacy.rs:1"),

			String::from("Model/Changes.md:1"),

			String::from("README.md:1"),
		]
	);
}

#[test]
fn fcd_scan_reports_no_legacy_reference_in_the_authored_tree() {

	let Found = Check::Shared_Framework::Fcd_Hits(&Root());

	assert!(Found.is_empty(), ".fcd reintroduced:\n{}", Found.join("\n"));
}

// ---------------------------------------------------------------------------
// Acronym naming ratchet (IDEA-NAM-01)
// ---------------------------------------------------------------------------

fn Scratch(Prefix:&str) -> std::path::PathBuf {

	TestSupport::Scratch::Dir::Fn("land-validate", Prefix)
}

fn Write_Fixture(Root:&std::path::Path, Relative:&str, Content:&str) {

	TestSupport::Scratch::Write::Fn(Root, Relative, Content);
}

#[test]
fn acronym_naming_normalizes_boundary_words_and_preserves_canonical_ones() {

	use Check::Acronym_Naming::{Find_Improper, Normalize};

	assert_eq!(Find_Improper("ParseJson"), Some(("Json", "JSON")));

	assert_eq!(Normalize("ParseJson"), "ParseJSON");

	assert_eq!(Find_Improper("GRPCEndpoint"), Some(("GRPC", "gRPC")));

	assert_eq!(Normalize("GRPCEndpoint"), "gRPCEndpoint");

	assert_eq!(Find_Improper("UserId"), Some(("Id", "ID")));

	assert_eq!(Normalize("UserId"), "UserID");

	assert_eq!(Normalize("UserIds"), "UserIDs");

	assert_eq!(Find_Improper("ReactorScmReplay"), Some(("Scm", "SCM")));

	assert_eq!(Normalize("ReactorScmReplay"), "ReactorSCMReplay");

	assert_eq!(Normalize("TauriProfileAcl"), "TauriProfileACL");

	assert_eq!(Normalize("JsoncValue"), "JSONCValue");

	assert_eq!(Normalize("GraphQlQuery"), "GraphQLQuery");

	assert_eq!(Normalize("GraphQLQuery"), "GraphQLQuery");

	for Canonical in [
		"Identity",

		"JSONResponse",

		"UserID",

		"IDs",

		"URLs",

		"DTOs",

		"Rest",

		"Tauri",

		"Vine",

		"Sky",

		"Wind",

		"OTelExporter",

		"gRPCChannel",

		"VSCodeAPI",

		"WebSocketClient",

		"OAuthToken",
	] {
		assert_eq!(Find_Improper(Canonical), None, "{Canonical}");

		assert_eq!(Normalize(Canonical), Canonical, "{Canonical}");
	}
}

#[test]
fn acronym_naming_scan_skips_comments_strings_and_environment_names() {

	use Check::Acronym_Naming::{Counts, Scan_Text};

	let mut Counts = Counts::default();

	Scan_Text(
		"Element/Example/Source/Library.rs",

		r##"
// BadJson in a line comment
/* BadGrpc in a block comment */
const Text:&str = "BadOtel";
const Raw:&str = r#"BadHttp in raw string"#;
const OTEL_EXPORTER_OTLP_ENDPOINT:&str = "x";
const GITHUB_TOKEN:&str = "y";
const __LAND_GRPC_ENDPOINT__:&str = "x";
const Wire:&str = "lifecycle:config:initialize mountain:exthost:request";
fn GoodUserID() { let _ = "BadWebsocket"; }
fn ParseJson() { let _ = 1; }
fn Identity() {}
"##,
		&mut Counts,
	);

	let Words:Vec<&str> = Counts.Words.keys().map(String::as_str).collect();

	assert!(Words.contains(&"ParseJson"), "{Words:?}");

	for Skipped in [
		"BadJson",

		"BadGrpc",

		"BadOtel",

		"BadHttp",

		"BadWebsocket",

		"OTEL_EXPORTER_OTLP_ENDPOINT",

		"GITHUB_TOKEN",

		"GoodUserID",

		"Identity",

		"__LAND_GRPC_ENDPOINT__",

		"lifecycle:config:initialize",

		"mountain:exthost:request",
	] {
		assert!(!Words.contains(&Skipped), "{Skipped} leaked into {Words:?}");
	}

	for Preserved in [
		"__LAND_GRPC_ENDPOINT__",

		"lifecycle:config:initialize",

		"mountain:exthost:request",
	] {
		assert!(!Counts.Abbreviations.contains_key(Preserved), "{Preserved}");

		assert!(!Counts.Action_Names.contains_key(Preserved), "{Preserved}");
	}

	let mut Script = Counts::default();

	Scan_Text(
		"Element/Example/Source/App.ts",

		"// BadJson\nconst Greeting = 'BadGrpc';\nconst Clean = \"BadOtel\";\nconst Global = window.__LAND_GRPC_ENDPOINT__;\nconst Wire = \"lifecycle:config:initialize mountain:exthost:request\";\nfunction ParseJson() {}\n",

		&mut Script,
	);

	assert!(Script.Words.contains_key("ParseJson"));

	assert!(!Script.Words.contains_key("BadJson"));

	assert!(!Script.Words.contains_key("BadGrpc"));

	assert!(!Script.Words.contains_key("BadOtel"));

	for Preserved in [
		"__LAND_GRPC_ENDPOINT__",

		"lifecycle:config:initialize",

		"mountain:exthost:request",
	] {
		assert!(!Script.Words.contains_key(Preserved), "{Preserved}");

		assert!(!Script.Abbreviations.contains_key(Preserved), "{Preserved}");

		assert!(!Script.Action_Names.contains_key(Preserved), "{Preserved}");
	}
}

#[test]
fn acronym_naming_ratchet_reports_only_words_absent_from_the_baseline() {

	use Check::Acronym_Naming::{Baseline_Relative, Run};

	let Fixture = Scratch("acronym");

	Write_Fixture(
		&Fixture,

		"Element/Example/Source/Library.rs",

		"fn LegacyJson() {}\nfn NewGrpc() {}\n",
	);

	Write_Fixture(
		&Fixture,

		Baseline_Relative,

		r#"{"Schema":2,"Words":["LegacyJson","StaleJson"]}"#,
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Options);

	let Warnings:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Warning)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Warnings.iter().any(|Each| Each.contains("NewGrpc")),

		"{Warnings:?}"
	);

	assert!(
		!Warnings.iter().any(|Each| Each.contains("LegacyJson")),

		"{Warnings:?}"
	);

	assert_eq!(Outcome.Counts().Error, 0);

	// --UpdateBaseline is removal-only: it drops StaleJson and never adds
	// NewGrpc.
	let Update = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	};

	assert_eq!(Run(&Update).Counts().Error, 0);

	let Baseline = std::fs::read_to_string(Fixture.join(Baseline_Relative))
		.expect("baseline");

	assert!(Baseline.contains("LegacyJson"), "{Baseline}");

	assert!(!Baseline.contains("StaleJson"), "{Baseline}");

	assert!(!Baseline.contains("NewGrpc"), "{Baseline}");

	let Second = Run(&Options);

	assert!(
		Second.Results.iter().any(|Each| {
			Each.Level == Report::Level::Warning
				&& Each.Check.contains("NewGrpc")
		}),

		"{:?}",

		Second.Results.iter().map(|Each| &Each.Check).collect::<Vec<_>>()
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn naming_full_words_flag_abbreviations_and_action_names_with_boundaries() {

	use Check::Acronym_Naming::{
		Find_Abbreviation,
		Find_Action,
		Normalize_Abbreviation,
		Normalize_Action,
	};

	assert_eq!(Find_Abbreviation("Out_Dir"), Some(("Dir", "Directory")));

	assert_eq!(Find_Abbreviation("Ignore_Dirs"), Some(("Dirs", "Directories")));

	assert_eq!(Find_Abbreviation("Env_Pairs"), Some(("Env", "Environment")));

	assert_eq!(
		Find_Abbreviation("BuildConfig"),

		Some(("Config", "Configuration"))
	);

	assert_eq!(Normalize_Abbreviation("Out_Dir"), "Out_Directory");

	assert_eq!(Normalize_Abbreviation("Ignore_Dirs"), "Ignore_Directories");

	assert_eq!(Normalize_Abbreviation("Env_Pairs"), "Environment_Pairs");

	assert_eq!(Normalize_Abbreviation("BuildConfig"), "BuildConfiguration");

	for Canonical in [
		"Configuration",

		"Environment",

		"Directory",

		"Argument",

		"Source",

		"Destination",

		"Message",

		"Request",

		"Response",

		"Error",

		"Function",

		"Err",

		"Fn",

		"FnOnce",
	] {
		assert_eq!(Find_Abbreviation(Canonical), None, "{Canonical}");

		assert_eq!(Normalize_Abbreviation(Canonical), Canonical, "{Canonical}");
	}

	assert_eq!(Find_Action("Parser"), Some(("Parser", "Parse")));

	assert_eq!(Find_Action("ConfigValidator"), Some(("Validator", "Validate")));

	assert_eq!(Find_Action("Renderer"), Some(("Renderer", "Render")));

	assert_eq!(Normalize_Action("ConfigValidator"), "ConfigValidate");

	assert_eq!(Normalize_Action("Renderer"), "Render");

	for Canonical in [
		"Parse",

		"Validate",

		"Render",

		"Resolve",

		"Build",

		"Read",

		"Write",

		"Collect",

		"Normalize",

		"Convert",

		"Err",

		"Fn",
	] {
		assert_eq!(Find_Action(Canonical), None, "{Canonical}");

		assert_eq!(Normalize_Action(Canonical), Canonical, "{Canonical}");
	}
}

#[test]
fn naming_scan_flags_abbreviations_and_action_names_but_preserves_language_names()

 {

	use Check::Acronym_Naming::{Counts, Scan_Text};

	let mut Counts = Counts::default();

	Scan_Text(
		"Element/Example/Source/Library.rs",

		r##"
// Out_Dir in a line comment
const Text:&str = "Parser Out_Dir";
fn Legacy_Config() { let Out_Dir = 1; let _ = Err(1); }
fn ParseJson() {}
fn Build_Renderer() {}
"##,
		&mut Counts,
	);

	assert!(Counts.Abbreviations.contains_key("Out_Dir"));

	assert!(Counts.Abbreviations.contains_key("Legacy_Config"));

	assert!(Counts.Action_Names.contains_key("Build_Renderer"));

	assert!(Counts.Words.contains_key("ParseJson"));

	for Skipped in ["Err", "Parser"] {
		assert!(!Counts.Abbreviations.contains_key(Skipped), "{Skipped}");

		assert!(!Counts.Action_Names.contains_key(Skipped), "{Skipped}");
	}
}

#[test]
fn naming_ratchet_scans_generated_output_and_abbreviations_with_removal_only_baseline()

 {

	use Check::Acronym_Naming::{Baseline_Relative, Run};

	let Fixture = Scratch("naming-generated");

	Write_Fixture(
		&Fixture,

		"Element/Example/Source/Library.rs",

		"fn LegacyConfig() {}\nfn NewParser() {}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Example/Source/Generated/Output.ts",

		"export const NewDir = 1;\n",
	);

	Write_Fixture(
		&Fixture,

		Baseline_Relative,

		r#"{"Schema":2,"Words":[],"Abbreviations":["LegacyConfig"],"Action_Names":[],"Generated_Words":[],"Generated_Abbreviations":["StaleDir"],"Generated_Action_Names":[]}"#,
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Options);

	let Warnings:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Warning)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Warnings.iter().any(|Each| Each.contains("NewParser")),

		"{Warnings:?}"
	);

	assert!(
		Warnings.iter().any(|Each| Each.contains("NewDir")),

		"{Warnings:?}"
	);

	assert!(
		!Warnings.iter().any(|Each| Each.contains("LegacyConfig")),

		"{Warnings:?}"
	);

	assert_eq!(Outcome.Counts().Error, 0);

	let Update = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	};

	assert_eq!(Run(&Update).Counts().Error, 0);

	let Baseline = std::fs::read_to_string(Fixture.join(Baseline_Relative))
		.expect("baseline");

	assert!(Baseline.contains("LegacyConfig"), "{Baseline}");

	assert!(!Baseline.contains("StaleDir"), "{Baseline}");

	assert!(!Baseline.contains("NewParser"), "{Baseline}");

	assert!(!Baseline.contains("NewDir"), "{Baseline}");

	let Second = Run(&Options);

	let Second_Warnings:Vec<String> = Second
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Warning)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Second_Warnings.iter().any(|Each| Each.contains("NewParser")),

		"{Second_Warnings:?}"
	);

	assert!(
		Second_Warnings.iter().any(|Each| Each.contains("NewDir")),

		"{Second_Warnings:?}"
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

// ---------------------------------------------------------------------------
// Change-impact verification selection (Validate::Select)
// ---------------------------------------------------------------------------

fn Impact(Affected:&[&str]) -> Select::Plan {

	let Request = Select::Request {
		Changed:false,

		Affected:Affected.iter().map(|Each| Each.to_string()).collect(),

		Owners:Vec::new(),

		Generators:Vec::new(),

		Shards:Vec::new(),
	};

	Select::Build(&Root(), &Request).expect("impact plan")
}

fn Names(List:&[Select::Selected]) -> Vec<String> {

	List.iter().map(|Each| Each.Name.clone()).collect()
}

#[test]
fn impact_selection_maps_matrix_owner_source_to_validator_tests_and_probes() {

	let Plan = Impact(&[
		"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",
	]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(Plan.Unmapped.is_empty(), "{:?}", Plan.Unmapped);

	assert!(
		Names(&Plan.Validators).iter().any(|Each| Each == "silent-failure"),

		"silent-failure must be selected: {:?}",

		Plan.Validators
	);

	assert!(
		Plan.Validators.len() < LibraryMaintain::Registry::Validators().len(),

		"declared inputs must narrow the selection below the full validator registry"
	);

	assert!(
		Plan.Rows.iter().any(|Each| {
			Each.Name == "bugclass.silent-failure"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Silent_Failure.rs")

						&& Reason.contains("matches matrix row")
				})
		}),

		"{:?}",

		Plan.Rows
	);

	assert!(
		Plan.Validators.iter().any(|Each| {
			Each.Name == "silent-failure"
				&& Each
					.Reasons
					.iter()
					.any(|Reason| Reason.contains("bugclass.silent-failure"))
		}),

		"{:?}",

		Plan.Validators
	);

	assert!(
		Plan.Unit_Tests.iter().any(|Each| {
			Each.Name
				== "Element/Maintain/Test/Validate.rs#silent_failure_ratchet_flags_regressions_and_requires_an_explicit_justified_baseline"
		}),

		"{:?}",

		Plan.Unit_Tests
	);
}

#[test]
fn impact_selection_maps_generator_input_to_generator_and_gate() {

	let Plan =
		Impact(&["Element/Common/Configuration/Source/Endpoint/Table.rs"]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(
		Plan.Generators.iter().any(|Each| {
			Each.Name == "Maintain.Codegen.Endpoint"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Endpoint/Table.rs")

						&& Reason.contains("input")
				})
		}),

		"{:?}",

		Plan.Generators
	);

	assert!(
		Plan.Gates.iter().any(|Each| Each.Name == "CodegenCheck"),

		"{:?}",

		Plan.Gates
	);

	assert!(
		Plan.Gates.iter().any(|Each| {
			Each.Name == "CodegenCheck"
				&& Each
					.Reasons
					.iter()
					.any(|Reason| Reason.contains("Maintain.Codegen.Endpoint"))
		}),

		"{:?}",

		Plan.Gates
	);
}

#[test]
fn impact_selection_maps_ledger_input_to_validators() {

	let Plan = Impact(&["Element/Mountain/tauri.conf.json"]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	let Validators = Names(&Plan.Validators);

	for Expected in ["derivations", "tauri-surface", "build-config"] {
		assert!(
			Validators.iter().any(|Each| Each == Expected),

			"expected validator {Expected}; got {Validators:?}"
		);
	}

	assert!(
		Plan.Generators.iter().any(|Each| {
			Each.Name == "Rest.Fact.TauriConfig"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("tauri.conf.json")

						&& Reason.contains("input")
				})
		}),

		"{:?}",

		Plan.Generators
	);

	assert!(
		Plan.Validators.iter().any(|Each| {
			Each.Name == "derivations"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Rest.Fact.TauriConfig")

						&& Reason.contains("resolves to validator")
				})
		}),

		"{:?}",

		Plan.Validators
	);
}

#[test]
fn impact_selection_maps_scenario_definition_to_probes_and_negative_control() {

	let Plan = Impact(&[
		"Element/Maintain/Scenario/Source/Definition/ConformanceStatusBar.toml",
	]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	let Scenarios = Names(&Plan.Scenarios);

	assert!(
		Scenarios.iter().any(|Each| Each == "conformance-statusbar-prettier"),

		"{Scenarios:?}"
	);

	assert!(
		Scenarios.iter().any(|Each| Each == "runner-negative-control"),

		"{Scenarios:?}"
	);

	let Probes = Names(&Plan.Probes);

	assert!(
		Probes.iter().any(|Each| {
			Each == "conformance-statusbar-prettier#status-item-once"
		}),

		"{Probes:?}"
	);

	assert!(
		Probes.iter().any(|Each| {
			Each == "conformance-statusbar-prettier#statusbar-duplicates-absent"
		}),

		"{Probes:?}"
	);

	assert!(
		Plan.Scenarios.iter().any(|Each| {
			Each.Name == "conformance-statusbar-prettier"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("ConformanceStatusBar.toml")

						&& Reason.contains("definition")
				})
		}),

		"{:?}",

		Plan.Scenarios
	);
}

#[test]
fn impact_selection_falls_back_to_full_matrix_for_unmapped_file() {

	let Unmapped = "Script/Unmapped_Example.rs";

	let Plan = Impact(&[Unmapped]);

	assert_eq!(Plan.Mode, Select::Mode::Full_Fallback);

	assert_eq!(Plan.Unmapped, vec![Unmapped.to_string()]);

	assert_eq!(
		Plan.Validators.len(),

		LibraryMaintain::Registry::Validators().len()
	);

	assert_eq!(
		Plan.Validators.len(),

		LibraryMaintain::Validate::Registry::All().len()
	);

	assert!(!Plan.Unit_Tests.is_empty());

	assert_eq!(Plan.Scenarios.len(), ::Scenario::Builtin::Identifiers().len());

	assert!(
		Plan.Validators.iter().all(|Each| {
			Each.Reasons.iter().any(|Reason| {
				Reason.contains("full-matrix fallback")

					&& Reason.contains(Unmapped)
			})
		}),

		"every fallback validator must explain the unmapped file"
	);
}

#[test]
fn impact_selection_maps_declared_validator_input_without_full_fallback() {

	let Plan = Impact(&[
		"Element/Maintain/Configuration/Source/Validate/Check/Defines.rs",
	]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(Plan.Unmapped.is_empty(), "{:?}", Plan.Unmapped);

	assert!(
		Plan.Validators.iter().any(|Each| {
			Each.Name == "defines"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Defines.rs")

						&& Reason.contains("declared file input")
				})
		}),

		"declared validator input must select defines: {:?}",

		Plan.Validators
	);

	assert!(
		Plan.Validators.len() < LibraryMaintain::Registry::Validators().len(),

		"declared inputs must narrow a validator source change below the full registry"
	);
}

#[test]
fn impact_selection_narrows_broad_generator_change_to_declared_checks() {

	let Plan = Impact(&[
		"Element/Maintain/Configuration/Source/Codegen/Engine/Run.rs",
	]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(Plan.Unmapped.is_empty(), "{:?}", Plan.Unmapped);

	assert!(
		Plan.Validators.iter().any(|Each| {
			Each.Name == "derivations"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Codegen")

						&& Reason.contains("declared file input")
				})
		}),

		"declared generator input must select derivations: {:?}",

		Plan.Validators
	);

	assert!(
		Plan.Gates.iter().any(|Each| {
			Each.Name == "CodegenCheck"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Codegen")

						&& Reason.contains("declared file input")
				})
		}),

		"declared generator input must select CodegenCheck: {:?}",

		Plan.Gates
	);

	assert!(
		Plan.Validators.len() < LibraryMaintain::Registry::Validators().len(),

		"a broad generator change must narrow below the full validator registry"
	);
}

#[test]
fn impact_selection_maps_generator_output_to_declared_validator_input() {

	let Plan = Impact(&["Element/Wind/Source/Configuration/Defines.ts"]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(
		Plan.Generators.iter().any(|Each| {
			Each.Name == "Maintain.Codegen.Sync"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Defines.ts") && Reason.contains("output")
				})
		}),

		"Defines.ts must select Maintain.Codegen.Sync: {:?}",

		Plan.Generators
	);

	assert!(
		Plan.Validators.iter().any(|Each| {
			Each.Name == "defines"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Maintain.Codegen.Sync")

						&& Reason.contains("declared file input")

						&& Reason.contains("Defines.ts")
				})
		}),

		"generator output must map to the validator declaring it: {:?}",

		Plan.Validators
	);
}

#[test]
fn impact_selection_uses_declared_owner_and_digest_inputs() {

	let Owner_Request = Select::Request {
		Changed:false,

		Affected:Vec::new(),

		Owners:vec![String::from("Exchange")],

		Generators:Vec::new(),

		Shards:Vec::new(),
	};

	let Owner_Plan =
		Select::Build(&Root(), &Owner_Request).expect("owner plan");

	assert_eq!(Owner_Plan.Mode, Select::Mode::Selected);

	assert!(
		Owner_Plan.Validators.iter().any(|Each| {
			Each.Name == "ownership"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("owner Exchange")

						&& Reason.contains("declared owner input Exchange")
				})
		}),

		"declared owner input must map Exchange to ownership: {:?}",

		Owner_Plan.Validators
	);

	let Generator_Request = Select::Request {
		Changed:false,

		Affected:Vec::new(),

		Owners:Vec::new(),

		Generators:vec![String::from("Maintain.Registry")],

		Shards:Vec::new(),
	};

	let Generator_Plan =
		Select::Build(&Root(), &Generator_Request).expect("generator plan");

	assert_eq!(Generator_Plan.Mode, Select::Mode::Selected);

	assert!(
		Generator_Plan.Validators.iter().any(|Each| {
			Each.Name == "derivations"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Maintain.Registry")

						&& Reason.contains("declared digest input")

						&& Reason.contains("DerivedGenerationRegistry")
				})
		}),

		"declared digest input must map Maintain.Registry to derivations: {:?}",

		Generator_Plan.Validators
	);
}

#[test]
fn impact_selection_declarations_cover_every_registered_check() {

	for Validator in LibraryMaintain::Registry::Validators() {
		assert!(
			!Validator.Inputs.is_empty(),

			"validator {} declares no inputs",

			Validator.Name
		);
	}

	for Gate in LibraryMaintain::Registry::Derivation_Gates() {
		assert!(
			!Gate.Inputs.is_empty(),

			"derivation gate {} declares no inputs",

			Gate.Name
		);
	}

	let Named = ::VerificationMatrix::Registry::Gate_Inputs();

	assert!(!Named.is_empty());

	for Gate in Named {
		assert!(
			!Gate.Inputs.is_empty(),

			"named gate {} declares no inputs",

			Gate.Name
		);
	}
}

#[test]
fn impact_selection_is_deterministic_and_every_check_has_a_reason() {

	let First = Impact(&[
		"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",

		"Element/Mountain/tauri.conf.json",
	]);

	let Second = Impact(&[
		"Element/Mountain/tauri.conf.json",

		"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",
	]);

	assert_eq!(First.To_JSON(), Second.To_JSON());

	assert_eq!(First.Changed, Second.Changed);

	assert!(First.Changed.windows(2).all(|Pair| Pair[0] <= Pair[1]));

	let Registry_Order:Vec<String> = LibraryMaintain::Registry::Validators()
		.iter()
		.map(|Each| Each.Name.to_string())
		.collect();

	let Selected_Order:Vec<String> = Names(&First.Validators);

	let Filtered:Vec<String> = Registry_Order
		.into_iter()
		.filter(|Each| Selected_Order.iter().any(|Name| Name == Each))
		.collect();

	assert_eq!(Selected_Order, Filtered);

	for List in [
		&First.Rows,

		&First.Generators,

		&First.Validators,

		&First.Gates,

		&First.Unit_Tests,

		&First.Vitest_Tests,

		&First.Scenarios,

		&First.Probes,
	] {
		for Each in List {
			assert!(
				!Each.Reasons.is_empty(),

				"selected check {} has no reason",

				Each.Name
			);
		}
	}
}

#[test]
fn impact_selection_owner_and_generator_inputs_are_validated() {

	let Owner_Request = Select::Request {
		Changed:false,

		Affected:Vec::new(),

		Owners:vec![String::from("Maintain")],

		Generators:Vec::new(),

		Shards:Vec::new(),
	};

	let Owner_Plan =
		Select::Build(&Root(), &Owner_Request).expect("owner plan");

	assert_eq!(Owner_Plan.Mode, Select::Mode::Selected);

	assert_eq!(
		Owner_Plan.Validators.len(),

		LibraryMaintain::Registry::Validators().len()
	);

	assert!(!Owner_Plan.Generators.is_empty());

	let Generator_Request = Select::Request {
		Changed:false,

		Affected:Vec::new(),

		Owners:Vec::new(),

		Generators:vec![String::from("Maintain.Codegen.Endpoint")],

		Shards:Vec::new(),
	};

	let Generator_Plan =
		Select::Build(&Root(), &Generator_Request).expect("generator plan");

	assert!(
		Names(&Generator_Plan.Generators)
			.iter()
			.any(|Each| Each == "Maintain.Codegen.Endpoint")
	);

	assert!(
		Names(&Generator_Plan.Gates).iter().any(|Each| Each == "CodegenCheck")
	);

	let Unknown_Owner = Select::Request {
		Changed:false,

		Affected:Vec::new(),

		Owners:vec![String::from("Missing")],

		Generators:Vec::new(),

		Shards:Vec::new(),
	};

	let Owner_Error = Select::Build(&Root(), &Unknown_Owner)
		.expect_err("unknown owner must be refused");

	assert!(Owner_Error.contains("unknown owner 'Missing'"), "{Owner_Error}");

	let Unknown_Generator = Select::Request {
		Changed:false,

		Affected:Vec::new(),

		Owners:Vec::new(),

		Generators:vec![String::from("Maintain.Missing")],

		Shards:Vec::new(),
	};

	let Generator_Error = Select::Build(&Root(), &Unknown_Generator)
		.expect_err("unknown generator must be refused");

	assert!(
		Generator_Error.contains("unknown generator 'Maintain.Missing'"),

		"{Generator_Error}"
	);
}

#[test]
fn impact_selection_parses_porcelain_lines_and_full_request() {

	assert_eq!(
		Select::Parse_Porcelain(
			" M Element/Maintain/Configuration/Source/Validate/Select.rs"
		),

		vec!["Element/Maintain/Configuration/Source/Validate/Select.rs"]
	);

	assert_eq!(
		Select::Parse_Porcelain("?? Element/New File.rs"),

		vec!["Element/New File.rs"]
	);

	assert_eq!(
		Select::Parse_Porcelain("R  old.rs -> new.rs"),

		vec!["old.rs", "new.rs"]
	);

	let Full =
		Select::Build(&Root(), &Select::Request::default()).expect("full plan");

	assert_eq!(Full.Mode, Select::Mode::Full);

	assert_eq!(
		Full.Validators.len(),

		LibraryMaintain::Registry::Validators().len()
	);

	assert_eq!(Full.Scenarios.len(), ::Scenario::Builtin::Identifiers().len());

	assert!(Full.Changed.is_empty());

	assert!(Full.Unmapped.is_empty());
}

#[test]
fn validate_cli_accepts_impact_selection_flags() {

	use clap::Parser;

	use LibraryMaintain::CLI::{Root::CLIRootRow as CLIRoot, Verb::CLIVerbEnumType as Verb};

	let Parsed = CLIRoot::try_parse_from([
		"Maintain",

		"Validate",

		"--Changed",

		"--Affected",

		"a.rs,b.rs",

		"--Owner",

		"Maintain",

		"--Generator",

		"Maintain.Codegen.Endpoint",

		"--Plan",

		"--JSON",
	])
	.expect("Validate selection flags parse");

	match Parsed.Verb {
		Some(Verb::Validate {
			Changed,
			Affected,
			Owner,
			Generator,
			Plan,
			JSON,
			..
		}) => {
			assert!(Changed);

			assert_eq!(Affected, vec!["a.rs", "b.rs"]);

			assert_eq!(Owner, vec!["Maintain"]);

			assert_eq!(Generator, vec!["Maintain.Codegen.Endpoint"]);

			assert!(Plan);

			assert!(JSON);
		},

		Other => panic!("expected Validate verb, got {Other:?}"),
	}
}

#[test]
fn shard_mapping_reuses_store_shard_taxonomy() {

	let Names = LibraryMaintain::Validate::Shard::Names();

	let Expected:Vec<String> = Store::Shard::All::Fn()
		.into_iter()
		.map(|Each| Each.Name().to_string())
		.collect();

	assert_eq!(Names, Expected);

	assert!(Names.iter().any(|Each| Each == "Derived"));

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Section(
			"Target/Knowledge.redb#Contract.Service"
		),

		vec!["Contract"]
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Section(
			"Target/Knowledge.redb#Upstream.VSCodeProtocol"
		),

		vec!["Upstream"]
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Section(
			"Target/Knowledge.redb#DerivedDecisionPolicy"
		),

		vec!["Derived"]
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Section("Target/Knowledge.redb"),

		Names
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Path(
			"Substrate/Store/Source/Contract/Service/Service.rs"
		),

		vec!["Contract"]
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Path(
			"Substrate/Store/Source/Derived/Kind.rs"
		),

		vec!["Derived"]
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Path(
			"Substrate/Store/Source/Cache/FactScan.rs"
		),

		vec!["Upstream"]
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Path(
			"Substrate/Store/Source/Shard/All.rs"
		),

		Names
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Of_Path(
			"Substrate/Tabular/Source/Record/Descriptor.rs"
		),

		Names
	);

	assert!(
		LibraryMaintain::Validate::Shard::Of_Path("Element/Common/Source/X.ts")
			.is_empty()
	);

	assert_eq!(
		LibraryMaintain::Validate::Shard::Normalize("Contract")
			.expect("known shard"),

		"Contract"
	);

	let Unknown = LibraryMaintain::Validate::Shard::Normalize("Missing")
		.expect_err("unknown shard must be refused");

	assert!(Unknown.contains("unknown knowledge shard"), "{Unknown}");

	let Service =
		LibraryMaintain::Validate::Shard::Of_Validator("service-graph");

	assert!(Service.iter().any(|Each| Each == "Contract"), "{Service:?}");

	let Fact_Keys = LibraryMaintain::Validate::Shard::Of_Validator("fact-keys");

	assert!(Fact_Keys.iter().any(|Each| Each == "Upstream"), "{Fact_Keys:?}");

	assert!(Fact_Keys.iter().any(|Each| Each == "Contract"), "{Fact_Keys:?}");

	let Mountain = LibraryMaintain::Validate::Shard::Of_Gate(
		"MountainSourceGeneratedCheck",
	);

	assert!(Mountain.iter().any(|Each| Each == "Upstream"), "{Mountain:?}");

	let Implementation =
		LibraryMaintain::Validate::Shard::Of_Gate("ImplementationStateCheck");

	assert!(
		Implementation.iter().any(|Each| Each == "Derived"),

		"{Implementation:?}"
	);

	assert!(
		LibraryMaintain::Validate::Shard::Of_Validator("defines").is_empty()
	);
}

#[test]
fn shard_selection_selects_only_shard_mapped_checks() {

	let Request = Select::Request {
		Shards:vec![String::from("Contract")],
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root(), &Request).expect("shard plan");

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert_eq!(Names(&Plan.Shards), vec!["Contract"]);

	let Validators = Names(&Plan.Validators);

	assert!(
		Validators.iter().any(|Each| Each == "service-graph"),

		"{Validators:?}"
	);

	assert!(
		Validators.iter().any(|Each| Each == "fact-keys"),

		"{Validators:?}"
	);

	assert!(!Validators.iter().any(|Each| Each == "defines"), "{Validators:?}");

	assert!(
		Validators.len() < LibraryMaintain::Registry::Validators().len(),

		"shard selection must narrow below the full validator registry"
	);

	assert!(
		Plan.Validators.iter().all(|Each| !Each.Reasons.is_empty()),

		"every selected validator must carry its reasons: {:?}",

		Plan.Validators
	);

	assert!(
		Plan.Validators.iter().any(|Each| {
			Each.Name == "service-graph"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("knowledge shard Contract")
				})
		}),

		"shard mapping must explain service-graph: {:?}",

		Plan.Validators
	);

	let Derived = Select::Request {
		Shards:vec![String::from("Derived")],
		..Select::Request::default()
	};

	let Derived_Plan =
		Select::Build(&Root(), &Derived).expect("derived shard plan");

	assert_eq!(Names(&Derived_Plan.Shards), vec!["Derived"]);

	assert!(
		Names(&Derived_Plan.Validators)
			.iter()
			.any(|Each| Each == "knowledge-dce"),

		"{:?}",

		Derived_Plan.Validators
	);

	assert!(
		Names(&Derived_Plan.Gates)
			.iter()
			.any(|Each| Each == "DecisionPolicyCheck"),

		"{:?}",

		Derived_Plan.Gates
	);
}

#[test]
fn shard_selection_expands_changed_store_file_and_is_deterministic() {

	let Request =
		Select::Request { Changed:true, ..Select::Request::default() };

	let Plan = Select::Build_With_Changed(
		&Root(),

		&Request,

		vec![String::from(
			"Substrate/Store/Source/Contract/Service/Service.rs",
		)],
	)
	.expect("changed store file plan");

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(Plan.Unmapped.is_empty(), "{:?}", Plan.Unmapped);

	assert_eq!(Names(&Plan.Shards), vec!["Contract"]);

	assert!(
		Names(&Plan.Validators).iter().any(|Each| Each == "service-graph"),

		"{:?}",

		Plan.Validators
	);

	assert!(
		Plan.Shards.iter().all(|Each| {
			Each.Reasons.iter().any(|Reason| {
				Reason.contains("affects knowledge shard Contract")
			})
		}),

		"{:?}",

		Plan.Shards
	);

	let Forward = Select::Request {
		Shards:vec![String::from("Contract"), String::from("Upstream")],
		..Select::Request::default()
	};

	let Reverse = Select::Request {
		Shards:vec![String::from("Upstream"), String::from("Contract")],
		..Select::Request::default()
	};

	let First = Select::Build(&Root(), &Forward).expect("forward shard plan");

	let Second = Select::Build(&Root(), &Reverse).expect("reverse shard plan");

	assert_eq!(
		First.To_JSON(),

		Second.To_JSON(),

		"shard selection must be order independent"
	);

	assert_eq!(Names(&First.Shards), vec!["Contract", "Upstream"]);

	let Selected = Names(&First.Validators);

	let Order:Vec<String> = LibraryMaintain::Registry::Validators()
		.iter()
		.map(|Each| Each.Name.to_string())
		.filter(|Each| Selected.contains(Each))
		.collect();

	assert_eq!(
		Selected, Order,

		"validators stay in registry order regardless of shard request order"
	);
}

#[test]
fn shard_selection_validates_names_and_full_and_unchanged_plans() {

	let Unknown = Select::Request {
		Shards:vec![String::from("Missing")],
		..Select::Request::default()
	};

	let Error = Select::Build(&Root(), &Unknown)
		.expect_err("unknown shard must be refused");

	assert!(Error.contains("unknown knowledge shard"), "{Error}");

	let Full =
		Select::Build(&Root(), &Select::Request::default()).expect("full plan");

	assert_eq!(Names(&Full.Shards), LibraryMaintain::Validate::Shard::Names());

	assert!(Full.Shards.iter().all(|Each| !Each.Reasons.is_empty()));

	let Unchanged = Select::Build_With_Changed(
		&Root(),

		&Select::Request { Changed:true, ..Select::Request::default() },

		Vec::new(),
	)
	.expect("unchanged plan");

	assert_eq!(Unchanged.Mode, Select::Mode::Unchanged);

	assert!(Unchanged.Shards.is_empty());
}

#[test]
fn shard_group_preserves_canonical_shard_order() {

	let Names:Vec<String> = LibraryMaintain::Registry::Validators()
		.iter()
		.map(|Each| Each.Name.to_string())
		.collect();

	let Groups = LibraryMaintain::Validate::Shard::Group(&Names, |Name| {
		LibraryMaintain::Validate::Shard::Of_Validator(Name)
	});

	let Order = LibraryMaintain::Validate::Shard::Names();

	let mut Last:Option<usize> = None;

	for (Shard, Members) in &Groups {
		assert!(!Members.is_empty());

		if Shard.is_empty() {
			assert_eq!(
				Groups.last().map(|(Key, _)| Key.as_str()),

				Some(""),

				"the unsharded group must be last"
			);

			continue;
		}

		let At = Order
			.iter()
			.position(|Each| Each == Shard)
			.expect("group shard must be a Store::Shard name");

		if let Some(Previous) = Last {
			assert!(At > Previous, "groups must follow Store::Shard order");
		}

		Last = Some(At);
	}

	let Total:usize = Groups.iter().map(|(_, Members)| Members.len()).sum();

	assert_eq!(Total, Names.len(), "every validator appears exactly once");
}

#[test]
fn cli_accepts_shard_flag_on_validate_gate_and_test() {

	use clap::Parser;

	use LibraryMaintain::CLI::{Root::CLIRootRow as CLIRoot, Verb::CLIVerbEnumType as Verb};

	let Parsed = CLIRoot::try_parse_from([
		"Maintain",

		"Validate",

		"--Shard",

		"Contract,Upstream",

		"--Plan",
	])
	.expect("Validate --Shard parses");

	match Parsed.Verb {
		Some(Verb::Validate { Shard, .. }) => {
			assert_eq!(Shard, vec!["Contract", "Upstream"]);
		},

		Other => panic!("expected Validate verb, got {Other:?}"),
	}

	let Gate = CLIRoot::try_parse_from([
		"Maintain", "Gate", "--Shard", "Contract", "--Plan",
	])
	.expect("Gate --Shard parses");

	match Gate.Verb {
		Some(Verb::Gate { Shard, .. }) => {
			assert_eq!(Shard, vec!["Contract"]);
		},

		Other => panic!("expected Gate verb, got {Other:?}"),
	}

	let Test = CLIRoot::try_parse_from([
		"Maintain", "Test", "--Shard", "Derived", "--Plan",
	])
	.expect("Test --Shard parses");

	match Test.Verb {
		Some(Verb::Test { Shard, .. }) => {
			assert_eq!(Shard, vec!["Derived"]);
		},

		Other => panic!("expected Test verb, got {Other:?}"),
	}
}

#[test]
fn test_shard_groups_suites_by_canonical_shard_order() {

	use LibraryMaintain::Test::{Impact, Shard as Test_Shard};

	let Suite = |Name:&str, Path:&str| {
		Impact::Suite {
			Kind:Impact::Kind::Rust,

			Name:Name.to_string(),

			Path:Path.to_string(),

			Package:String::from("Substrate/Store"),

			Package_Name:String::from("LibraryStore"),

			Target:String::new(),

			Filters:Vec::new(),

			Negative_Controls:false,

			Reasons:Vec::new(),
		}
	};

	let Plan = Impact::Plan {
		Mode:Impact::Mode::Selected,

		Changed:Vec::new(),

		Unmapped:Vec::new(),

		Suites:vec![
			Suite("unsharded", "Element/Maintain/Test/Validate.rs"),

			Suite("upstream", "Substrate/Store/Source/Upstream/FactScan.rs"),

			Suite(
				"contract",

				"Substrate/Store/Source/Contract/Service/Service.rs",
			),
		],

		Impact:Default::default(),

		Notes:Vec::new(),
	};

	let Groups = Test_Shard::Groups(&Plan);

	let Keys:Vec<String> =
		Groups.iter().map(|(Shard, _)| Shard.clone()).collect();

	assert_eq!(Keys, vec!["Contract", "Upstream", String::new()]);

	assert_eq!(Groups[0].1.len(), 1);

	assert_eq!(Groups[0].1[0].Name, "contract");

	assert_eq!(Groups[1].1[0].Name, "upstream");

	assert_eq!(Groups[2].1[0].Name, "unsharded");
}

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

// ---------------------------------------------------------------------------
// Dependency graph validator (IDEA-DEP-01)
// ---------------------------------------------------------------------------

#[test]
fn dependency_graph_reports_unused_test_only_feature_workspace_and_legacy_debt()

{

	use Check::Dependency_Graph::{Baseline_Relative, Findings, Run, Scan};

	let Fixture = Scratch("dependency-graph");

	Write_Fixture(
		&Fixture,

		"Cargo.toml",

		r#"[workspace]
members = ["Crate"]
[workspace.dependencies]
Used = { path = "Crate" }
UnusedNormal = { path = "Crate" }
OptionalUsed = { path = "Crate" }
TestOnly = { path = "Crate" }
Leaky = { path = "Crate" }
BadDefault = { path = "Crate" }
UsedDev = { path = "Crate" }
UnusedDev = { path = "Crate" }
UsedBuild = { path = "Crate" }
UnusedBuild = { path = "Crate" }
BuildOnlyIncluded = { path = "Crate" }
Unreferenced = { path = "Crate" }
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Cargo.toml",

		r#"[package]
name = "Crate"
version = "0.0.0"
edition = "2021"
build = "Configuration/Build.rs"

[features]
default = []
Alpha = ["dep:OptionalUsed"]
Broken = ["dep:Missing", "Ghost/Feat", "NoSuchFeature"]
Dead = []
Reach = ["Alpha"]

[dependencies]
Used = { workspace = true }
UnusedNormal = { workspace = true }
OptionalUsed = { workspace = true, optional = true }
TestOnly = { workspace = true }
Leaky = { workspace = true }
MissingWs = { workspace = true }
BadDefault = { workspace = true, default-features = false }
sha2 = "0.10"
oxc_parser = "0.1"

[dev-dependencies]
UsedDev = { workspace = true }
UnusedDev = { workspace = true }

[build-dependencies]
UsedBuild = { workspace = true }
UnusedBuild = { workspace = true }
BuildOnlyIncluded = { workspace = true }

[[test]]
name = "Integration"
path = "Test/Integration.rs"
required-features = ["MissingReq"]
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Library.rs",

		r#"#[cfg(feature = "Alpha")]
fn Use() {
	let _ = Used::X;
	let _ = BadDefault::Z;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Test/Integration.rs",

		r#"fn T() {
	let _ = TestOnly::A;
	let _ = Leaky::B;
	let _ = UsedDev::C;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Build.rs",

		r#"fn Main() {
	let _ = UsedBuild::D;
	#[path = "../Included.rs"]
	mod Included;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Included.rs",

		"fn I() { let _ = BuildOnlyIncluded::E; }\n",
	);

	let Findings:Findings = Scan(&Fixture).expect("scan fixture");

	assert!(Findings.Unused.iter().any(|Each| Each.contains("UnusedNormal")));

	assert!(Findings.Unused.iter().any(|Each| Each.contains("UnusedDev")));

	assert!(Findings.Unused.iter().any(|Each| Each.contains("UnusedBuild")));

	assert!(!Findings.Unused.iter().any(|Each| Each.contains("UsedBuild")));

	assert!(
		!Findings.Unused.iter().any(|Each| Each.contains("BuildOnlyIncluded"))
	);

	assert!(Findings.Test_Only.iter().any(|Each| Each.contains("TestOnly")));

	assert!(Findings.Test_Only.iter().any(|Each| Each.contains("Leaky")));

	assert!(
		Findings
			.Feature_Problems
			.iter()
			.any(|Each| Each.contains("dep:Missing"))
	);

	assert!(
		Findings
			.Feature_Problems
			.iter()
			.any(|Each| Each.contains("Ghost/Feat"))
	);

	assert!(
		Findings
			.Feature_Problems
			.iter()
			.any(|Each| Each.contains("NoSuchFeature"))
	);

	assert!(
		Findings
			.Feature_Problems
			.iter()
			.any(|Each| Each.contains("MissingReq"))
	);

	assert!(
		Findings
			.Workspace_Problems
			.iter()
			.any(|Each| Each.contains("MissingWs"))
	);

	assert!(
		Findings
			.Workspace_Problems
			.iter()
			.any(|Each| Each.contains("BadDefault"))
	);

	assert!(Findings.Dead_Features.iter().any(|Each| Each.contains("`Dead`")));

	assert!(
		!Findings.Dead_Features.iter().any(|Each| Each.contains("`Alpha`"))
	);

	assert!(
		Findings
			.Unreferenced_Workspace
			.iter()
			.any(|Each| Each == "Unreferenced")
	);

	assert_eq!(Findings.Legacy_Direct, 2, "{:?}", Findings.Legacy_Samples);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let First = Run(&Options);

	assert_eq!(First.Counts().Error, 0);

	assert!(First.Results.iter().any(|Each| Each.Check == "ratchet baseline"));

	let Update = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	};

	let _ = Run(&Update);

	assert!(Fixture.join(Baseline_Relative).is_file());

	let Second = Run(&Options);

	assert_eq!(Second.Counts().Error, 0);

	assert!(
		!Second.Results.iter().any(|Each| Each.Check.contains("regressed"))
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

// ---------------------------------------------------------------------------
// Dependency graph scope controls (task-357)
// ---------------------------------------------------------------------------

#[test]
fn dependency_graph_excludes_nested_workspace_member_from_parent_usage() {

	use Check::Dependency_Graph::Scan;

	let Fixture = Scratch("dependency-graph-nested-member");

	Write_Fixture(
		&Fixture,

		"Cargo.toml",

		r#"[workspace]
members = ["Parent", "Parent/Leaf"]
[workspace.dependencies]
UsedInParent = { path = "Parent" }
LeafOnly = { path = "Parent/Leaf" }
LeafIntegrationOnly = { path = "Parent/Leaf" }
"#,
	);

	Write_Fixture(
		&Fixture,

		"Parent/Cargo.toml",

		r#"[package]
name = "Parent"
version = "0.0.0"
edition = "2021"

[lib]
path = "Configuration/Source/Library.rs"

[dependencies]
UsedInParent = { workspace = true }
LeafOnly = { workspace = true }
LeafIntegrationOnly = { workspace = true }
"#,
	);

	Write_Fixture(
		&Fixture,

		"Parent/Configuration/Source/Library.rs",

		r#"pub fn Use() {
	let _ = UsedInParent::X;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Parent/Leaf/Cargo.toml",

		r#"[package]
name = "Leaf"
version = "0.0.0"
edition = "2021"

[lib]
path = "Source/Library.rs"

[[test]]
name = "Integration"
path = "Test/Integration.rs"
"#,
	);

	Write_Fixture(
		&Fixture,

		"Parent/Leaf/Source/Library.rs",

		r#"pub fn Use() {
	let _ = LeafOnly::X;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Parent/Leaf/Test/Integration.rs",

		r#"fn T() {
	let _ = LeafIntegrationOnly::X;
}
"#,
	);

	let Findings = Scan(&Fixture).expect("scan fixture");

	assert_eq!(Findings.Members, 2);

	assert!(
		Findings.Unused.iter().any(|Each| Each.contains("LeafOnly")),

		"{:?}",

		Findings.Unused
	);

	assert!(
		Findings.Unused.iter().any(|Each| Each.contains("LeafIntegrationOnly")),

		"{:?}",

		Findings.Unused
	);

	assert!(
		!Findings.Unused.iter().any(|Each| Each.contains("UsedInParent")),

		"{:?}",

		Findings.Unused
	);

	assert!(
		!Findings
			.Test_Only
			.iter()
			.any(|Each| Each.contains("LeafIntegrationOnly")),

		"{:?}",

		Findings.Test_Only
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn dependency_graph_classifies_test_scope_by_module_structure_and_integration_directory()

 {

	use Check::Dependency_Graph::Scan;

	let Fixture = Scratch("dependency-graph-test-scope");

	Write_Fixture(
		&Fixture,

		"Cargo.toml",

		r#"[workspace]
members = ["Crate"]
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Cargo.toml",

		r#"[package]
name = "Crate"
version = "0.0.0"
edition = "2021"

[lib]
path = "Configuration/Source/Library.rs"

[features]
TestStage = []

[dependencies]
NormalModule = "1"
FeatureModule = "1"
CfgModuleOnly = "1"
PathTestOnly = "1"
IntegrationOnly = "1"
DefaultTestsOnly = "1"
InlineTestOnly = "1"
UnusedNormal = "1"

[dev-dependencies]
DevUsed = "1"
CfgDevUsed = "1"
InlineDevUsed = "1"

[[test]]
name = "Integration"
path = "Test/Integration.rs"
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Library.rs",

		r#"pub mod Test;

pub mod FeatureTest;

pub mod Terminal;

#[cfg(test)]
mod UnitTest;

#[cfg(test)]
mod Inline {
	fn Test() {
		let _ = InlineTestOnly::X;
		let _ = InlineDevUsed::X;
	}
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Test.rs",

		"pub mod Scenario;\n",
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Test/Scenario.rs",

		"pub mod Adapter;\n",
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Test/Scenario/Adapter.rs",

		"pub mod HTTP;\n",
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Test/Scenario/Adapter/HTTP.rs",

		r#"pub fn Use() {
	let _ = NormalModule::X;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/FeatureTest.rs",

		r#"pub fn Use() {
	let _ = FeatureModule::X;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/UnitTest.rs",

		r#"fn Test() {
	let _ = CfgModuleOnly::X;
	let _ = CfgDevUsed::X;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Terminal.rs",

		r#"#[cfg(test)]
#[path = "Terminal/Test.rs"]
pub mod Test;
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Terminal/Test.rs",

		"pub mod Child;\n",
	);

	Write_Fixture(
		&Fixture,

		"Crate/Configuration/Source/Terminal/Child.rs",

		r#"fn Test() {
	let _ = PathTestOnly::X;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/Test/Integration.rs",

		r#"fn T() {
	let _ = IntegrationOnly::X;
	let _ = DevUsed::X;
}
"#,
	);

	Write_Fixture(
		&Fixture,

		"Crate/tests/DefaultIntegration.rs",

		r#"fn T() {
	let _ = DefaultTestsOnly::X;
}
"#,
	);

	let Findings = Scan(&Fixture).expect("scan fixture");

	let Unused = Findings.Unused.join("\n");

	let Test_Only = Findings.Test_Only.join("\n");

	assert!(Unused.contains("UnusedNormal"), "{Unused}");

	for Normal in [
		"NormalModule",

		"FeatureModule",

		"DevUsed",

		"CfgDevUsed",

		"InlineDevUsed",
	] {
		assert!(!Unused.contains(Normal), "{Normal} in unused:\n{Unused}");

		assert!(
			!Test_Only.contains(Normal),

			"{Normal} in test-only:\n{Test_Only}"
		);
	}

	for Test_Only_Dependency in [
		"CfgModuleOnly",

		"PathTestOnly",

		"IntegrationOnly",

		"DefaultTestsOnly",

		"InlineTestOnly",
	] {
		assert!(
			Test_Only.contains(Test_Only_Dependency),

			"{Test_Only_Dependency} missing from test-only:\n{Test_Only}"
		);

		assert!(
			!Unused.contains(Test_Only_Dependency),

			"{Test_Only_Dependency} in unused:\n{Unused}"
		);
	}

	let _ = std::fs::remove_dir_all(&Fixture);
}

// ---------------------------------------------------------------------------
// Upstream test applicability overlay (IDEA-TEST-01)
// ---------------------------------------------------------------------------

#[test]
fn test_applicability_accepts_the_authored_profile() {

	use Check::Test_Applicability::{Profile_Relative, Validate_File};

	let Summary = Validate_File(&Root().join(Profile_Relative))
		.expect("authored applicability profile is valid");

	assert!(Summary.Rules >= 8, "{Summary:?}");

	assert!(Summary.Titles > 0, "{Summary:?}");

	assert!(Summary.Conditional > 0, "{Summary:?}");
}

#[test]
fn test_applicability_rejects_structural_violations() {

	use Check::Test_Applicability::Validate_Profile;

	let Valid = serde_json::json!({
		"rules": [{
			"class": "known-upstream-defect",
			"evidence": "proof",
			"id": "good",
			"module": "vs/example/test",
			"reason": "why",
			"requires": {
				"brandProfile": "land-branded",
				"capabilities": { "git": true },
				"fixture": { "path": "a/b.css", "sha256": "0000000000000000000000000000000000000000000000000000000000000000" }
			},
			"titles": ["one"]
		}],
		"schema": "land.test.applicability.v1"
	});

	assert!(Validate_Profile(&Valid).is_ok());

	let Broken = serde_json::json!({
		"rules": [
			{
				"class": "not-a-class",
				"evidence": "",
				"id": "dup",
				"module": "vs/example/test",
				"reason": " ",
				"requires": {
					"brandProfile": [],
					"capabilities": { "git": "yes" },
					"fixture": { "path": "", "sha256": "xyz" },
					"unknownKey": true
				},
				"titlePatterns": ["("],
				"titles": ["same", "same"]
			},
			{
				"class": "intentional-variant",
				"evidence": "proof",
				"id": "dup",
				"module": "vs/example/test",
				"reason": "why"
			}
		],
		"schema": "wrong.schema"
	});

	let Problems = Validate_Profile(&Broken).expect_err("broken profile");

	let Joined = Problems.join("\n");

	for Expected in [
		"schema",

		"class must be one of",

		"reason must be a non-empty string",

		"evidence must be a non-empty string",

		"duplicate title",

		"invalid title pattern",

		"unknown requires key",

		"requires.brandProfile",

		"requires.capabilities.git must be a boolean",

		"requires.fixture.path",

		"requires.fixture.sha256",

		"declares no title",

		"duplicate rule id",
	] {
		assert!(
			Joined.contains(Expected),

			"missing {Expected:?} in:\n{Joined}"
		);
	}
}

#[test]
fn acronym_owner_fn_is_byte_identical_and_validator_mappings_match() {

	use Check::Acronym_Naming;

	use Store::Build::Emit::Command_Registry::Acronym;

	// `Acronym::Fn` stays the generated-identifier contract: registry mappings
	// only.
	for (Input, Expected) in [
		("JsonReader", "JSONReader"),

		("GrpcChannel", "gRPCChannel"),

		("UserId", "UserID"),

		("UserIdList", "UserIDList"),

		("HttpsUrl", "HTTPSURL"),

		("MacOs", "MacOS"),

		("Os", "OS"),

		("MacOS", "MacOS"),

		("Identity", "Identity"),

		("ReactorScmReplay", "ReactorScmReplay"),
	] {
		assert_eq!(Acronym::Fn(Input), Expected, "Fn({Input})");
	}

	// The validator reuses the one canonical table and boundary owner.
	assert_eq!(
		Acronym_Naming::Registry_Mappings.len(),

		Acronym::Registry_Mappings.len()
	);

	assert_eq!(
		Acronym_Naming::Internal_Mappings.len(),

		Acronym::Internal_Mappings.len()
	);

	assert_eq!(
		Acronym_Naming::All_Caps_Improper.len(),

		Acronym::All_Caps_Improper.len()
	);

	for Identifier in [
		"ParseJson",

		"GRPCEndpoint",

		"UserId",

		"UserIds",

		"ReactorScmReplay",

		"TauriProfileAcl",

		"JsoncValue",

		"GraphQlQuery",

		"Identity",

		"UserID",

		"OTelExporter",
	] {
		assert_eq!(
			Acronym_Naming::Find_Improper(Identifier),

			Acronym::Find_Improper(Identifier)
		);

		assert_eq!(
			Acronym_Naming::Normalize(Identifier),

			Acronym::Normalize(Identifier)
		);
	}

	assert_eq!(Acronym::Normalize("ReactorScmReplay"), "ReactorSCMReplay");

	assert_eq!(Acronym::Normalize("ParseJson"), "ParseJSON");

	assert_eq!(Acronym::Normalize("UserId"), "UserID");

	assert_eq!(Acronym::Normalize("OTELExporter"), "OTelExporter");
}

#[test]
fn silent_failure_ratchet_flags_regressions_and_requires_an_explicit_justified_baseline()

 {

	use Check::Silent_Failure::{Baseline_Relative, Run};

	let Fixture = Scratch("silent-failure");

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Sample.ts",

		"try { Run(); } catch {}\n",
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	assert!(Run(&Options).Counts().Error > 0, "a missing baseline must fail");

	let Update = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	};

	let _ = Run(&Update);

	assert!(Fixture.join(Baseline_Relative).is_file());

	let Seeded = Run(&Options);

	assert_eq!(Seeded.Counts().Error, 0, "{:?}", Seeded.Results);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Sample.ts",

		"try { Run(); } catch {}\ntry { Run(); } catch {}\n",
	);

	assert!(Run(&Options).Counts().Error > 0, "new silent debt must fail");

	let _ = std::fs::remove_dir_all(&Fixture);
}

// ---------------------------------------------------------------------------
// Execution spawn validator (bugclass.execution-spawn)
// ---------------------------------------------------------------------------

// The Legacy baseline is empty after PluginSandbox/Prepare migrated to
// Hosted::Process, so every raw fixture hit is a new error and no legacy
// allowance row is reported; the test name stays stable for its
// VerificationMatrix anchor.
#[test]
fn execution_spawn_flags_new_raw_construction_and_ratchets_legacy_files() {

	use Check::Execution_Spawn::Run;

	let Fixture = Scratch("execution-spawn");

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/NewSite.rs",

		"pub fn Start() {\n\tstd::thread::spawn(|| {});\n\tlet Runtime = tokio::runtime::Runtime::new();\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/RuntimeDrive.rs",

		"pub fn Drive(Handle: tokio::runtime::Handle) {\n\tHandle.spawn(async {});\n\tPlain.spawn(async {});\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Air/Configuration/Source/Authentication/AuthenticationService/Save/StartBackgroundTasks.rs",

		"pub fn Legacy() {\n\tstd::thread::spawn(|| {});\n\tstd::thread::spawn(|| {});\n}\n",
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

	assert_eq!(Errors.len(), 5, "{Errors:?}");

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Sample/Source/NewSite.rs:2")

				&& Each.contains("std::thread::spawn")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Sample/Source/NewSite.rs:3")

				&& Each.contains("tokio::runtime::Runtime::new")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Sample/Source/RuntimeDrive.rs:2")

				&& Each.contains("runtime method `.spawn`")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().all(|Each| !Each.contains("RuntimeDrive.rs:3")),

		"a plain receiver is not a runtime: {Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("StartBackgroundTasks.rs:2")

				&& Each.contains("std::thread::spawn")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("StartBackgroundTasks.rs:3")

				&& Each.contains("std::thread::spawn")
		}),

		"{Errors:?}"
	);

	assert!(
		Outcome
			.Results
			.iter()
			.all(|Each| Each.Check != "no-raw-execution-construction"),

		"a failing scan must not report the clean pass row: {:?}",

		Outcome.Results
	);

	assert!(
		Outcome
			.Results
			.iter()
			.all(|Each| Each.Check != "legacy-execution-construction"),

		"the Legacy baseline is empty, so no legacy row may be reported: {:?}",

		Outcome.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn execution_spawn_skips_cfg_test_owner_home_and_test_directories() {

	use Check::Execution_Spawn::Run;

	let Fixture = Scratch("execution-spawn-skip");

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/WithTests.rs",

		"pub fn Live() {}\n\n#[cfg(test)]\nmod Tests {\n\t#[test]\n\tfn Spawns() {\n\t\tstd::thread::spawn(|| {});\n\t}\n}\n\n#[cfg(all(test, feature = \"sample\"))]\nfn Helper() {\n\ttokio::spawn(async {});\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Hosted/Source/Execution/Sample.rs",

		"pub fn Spawn() {\n\tstd::thread::spawn(|| {});\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Test/Helper.rs",

		"pub fn Spawn() {\n\tstd::thread::spawn(|| {});\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Tests.rs",

		"pub fn Spawn() {\n\tstd::thread::spawn(|| {});\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Broken.rs",

		"pub fn Broken( {\n",
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Options);

	assert_eq!(Outcome.Counts().Error, 0, "{:?}", Outcome.Results);

	assert_eq!(Outcome.Counts().Warning, 1, "{:?}", Outcome.Results);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Check == "execution-spawn-parse"
				&& Each.Level == Report::Level::Warning
				&& Each.Detail.contains("Element/Sample/Source/Broken.rs")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Check == "no-raw-execution-construction"
				&& Each.Level == Report::Level::Pass
		}),

		"{:?}",

		Outcome.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

// ---------------------------------------------------------------------------
// Reload lifecycle validator (bugclass.reload-lifecycle)
// ---------------------------------------------------------------------------

fn Write_Lifecycle_Fixture(Root:&std::path::Path) {

	let Source = "Element/Mountain/Configuration/Source";

	Write_Fixture(
		Root,

		&format!("{Source}/RunTime/Lifecycle.rs"),

		"pub mod Window_Reload;\npub mod Extension_Host_Restart;\npub mod Update_Restart;\npub mod Workspace_Reload;\n",
	);

	Write_Fixture(
		Root,

		&format!("{Source}/RunTime/Lifecycle/Phase.rs"),

		"pub const Labels:&[&str] = &[\n\t\"quiesce\",\n\t\"save-persistence\",\n\t\"stop-process-supervisor\",\n\t\"release-session-scope\",\n\t\"start\",\n\t\"readiness\",\n\t\"restore\",\n];\n",
	);

	Write_Fixture(
		Root,

		&format!("{Source}/RunTime/Lifecycle/Flow.rs"),

		"pub const Flows:&[&str] = &[\n\t\"Window_Reload\",\n\t\"Extension_Host_Restart\",\n\t\"Debug_Service_Reload\",\n\t\"Update_Restart\",\n\t\"Workspace_Reload\",\n];\n",
	);

	Write_Fixture(
		Root,

		&format!("{Source}/RunTime/Lifecycle/Test.rs"),

		"fn Canonical_Order_Is_Quiesce_Through_Restore() {}\nfn Stale_Generation_Is_Rejected_After_A_New_Run_Begins() {}\nfn History_Is_Bounded_And_Sequences_Monotonic() {}\n",
	);

	Write_Fixture(
		Root,

		&format!(
			"{Source}/ProcessManagement/CocoonManagement/Lifecycle/HardKillCocoonImpl.rs"
		),

		"pub fn Fn() {\n\tStopProcessSupervisor::Fn();\n\tReleaseSessionScope::Fn();\n}\n",
	);

	Write_Fixture(
		Root,

		&format!(
			"{Source}/ProcessManagement/CocoonManagement/Launch/LaunchAndManageCocoonSideCar.rs"
		),

		"pub fn Fn() {\n\tReleaseSessionScope::Fn();\n}\n",
	);

	Write_Fixture(
		Root,

		&format!("{Source}/Command/Bootstrap/Commands/CommandReloadWindow.rs"),

		"pub fn Fn() {\n\tRunTime::Lifecycle::Window_Reload::Fn();\n}\n",
	);

	Write_Fixture(
		Root,

		&format!(
			"{Source}/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/StarterKill.rs"
		),

		"pub fn Fn() {\n\tRestart_Extension_Host();\n}\n",
	);

	Write_Fixture(
		Root,

		&format!(
			"{Source}/IPC/WindServiceHandlers/Native/NativeHost/Host/Process/Relaunch.rs"
		),

		"pub fn Fn() {\n\tUpdate_Restart::Fn();\n}\n",
	);

	Write_Fixture(
		Root,

		&format!(
			"{Source}/IPC/WindServiceHandlers/Editor/Workspaces/EnterWorkSpace.rs"
		),

		"pub fn Fn() {\n\tWorkspace_Reload::Begin();\n}\n",
	);

	Write_Fixture(
		Root,

		&format!(
			"{Source}/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/DebugServiceReload/Dispatch/Fn.rs"
		),

		"pub fn Fn() {\n\tFlow::Debug_Service_Reload();\n}\n",
	);
}

#[test]
fn reload_lifecycle_accepts_ordered_owner_and_reports_migrated_handlers() {

	use Check::Reload_Lifecycle::Run;

	let Fixture = Scratch("reload-lifecycle-accept");

	Write_Lifecycle_Fixture(&Fixture);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Options);

	assert_eq!(Outcome.Counts().Error, 0, "{:?}", Outcome.Results);

	assert_eq!(Outcome.Counts().Warning, 0, "{:?}", Outcome.Results);

	for Check_Name in [
		"phase-order",

		"state-machine-proofs",

		"hard-kill-order",

		"launch-release",

		"window-reload",
	] {
		assert!(
			Outcome.Results.iter().any(|Each| {
				Each.Check == Check_Name && Each.Level == Report::Level::Pass
			}),

			"missing pass `{Check_Name}`: {:?}",

			Outcome.Results
		);
	}

	assert_eq!(
		Outcome
			.Results
			.iter()
			.filter(|Each| {
				Each.Check == "flow-module" && Each.Level == Report::Level::Pass
			})
			.count(),

		4
	);

	assert_eq!(
		Outcome
			.Results
			.iter()
			.filter(|Each| {
				Each.Check == "flow" && Each.Level == Report::Level::Pass
			})
			.count(),

		5
	);

	assert_eq!(
		Outcome
			.Results
			.iter()
			.filter(|Each| {
				Each.Check == "handler-migration"
					&& Each.Level == Report::Level::Pass
			})
			.count(),

		4
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn reload_lifecycle_rejects_missing_owner_misordered_phases_and_bypassed_handlers()

 {

	use Check::Reload_Lifecycle::Run;

	let Missing = Scratch("reload-lifecycle-missing");

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Missing.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Empty = Run(&Options);

	assert_eq!(Empty.Results.len(), 1, "{:?}", Empty.Results);

	assert_eq!(Empty.Results[0].Level, Report::Level::Error);

	assert_eq!(Empty.Results[0].Check, "lifecycle-owner");

	assert!(
		Empty.Results[0].Detail.contains("RunTime/Lifecycle.rs is missing")
	);

	Write_Fixture(
		&Missing,

		"Element/Mountain/Configuration/Source/RunTime/Lifecycle.rs",

		"pub mod Window_Reload;\npub mod Extension_Host_Restart;\npub mod Update_Restart;\npub mod Workspace_Reload;\n",
	);

	let Phase_Missing = Run(&Options);

	assert_eq!(Phase_Missing.Results.len(), 1, "{:?}", Phase_Missing.Results);

	assert_eq!(Phase_Missing.Results[0].Level, Report::Level::Error);

	assert_eq!(Phase_Missing.Results[0].Check, "phase-order");

	assert!(Phase_Missing.Results[0].Detail.contains("Phase.rs is missing"));

	let _ = std::fs::remove_dir_all(&Missing);

	let Fixture = Scratch("reload-lifecycle-reject");

	Write_Lifecycle_Fixture(&Fixture);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Phase.rs",

		"pub const Labels:&[&str] = &[\n\t\"quiesce\",\n\t\"save-persistence\",\n\t\"stop-process-supervisor\",\n\t\"release-session-scope\",\n\t\"readiness\",\n\t\"start\",\n\t\"restore\",\n];\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/RunTime/Lifecycle.rs",

		"pub mod Window_Reload;\npub mod Extension_Host_Restart;\npub mod Update_Restart;\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Flow.rs",

		"pub const Flows:&[&str] = &[\n\t\"Window_Reload\",\n\t\"Extension_Host_Restart\",\n\t\"Update_Restart\",\n\t\"Workspace_Reload\",\n];\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/RunTime/Lifecycle/Test.rs",

		"fn Canonical_Order_Is_Quiesce_Through_Restore() {}\nfn Stale_Generation_Is_Rejected_After_A_New_Run_Begins() {}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Lifecycle/HardKillCocoonImpl.rs",

		"pub fn Fn() {\n\tReleaseSessionScope::Fn();\n\tStopProcessSupervisor::Fn();\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Launch/LaunchAndManageCocoonSideCar.rs",

		"pub fn Fn() {\n\tSpawn();\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/Command/Bootstrap/Commands/CommandReloadWindow.rs",

		"pub fn Fn() {\n\tRunTime::Lifecycle::Window_Reload::Fn();\n\teval(\"location.reload()\");\n}\n",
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

	assert_eq!(Errors.len(), 7, "{Errors:?}");

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("phase-order") && Each.contains("\"readiness\"")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("flow-module")

				&& Each.contains("pub mod Workspace_Reload;")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("flow ::") && Each.contains("Debug_Service_Reload")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("state-machine-proofs")),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("hard-kill-order")),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("launch-release")),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("window-reload") && Each.contains("location.reload()")
		}),

		"{Errors:?}"
	);

	assert_eq!(Outcome.Counts().Warning, 0, "{:?}", Outcome.Results);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn reload_lifecycle_reports_pending_handler_migration_as_warning() {

	use Check::Reload_Lifecycle::Run;

	let Fixture = Scratch("reload-lifecycle-warning");

	Write_Lifecycle_Fixture(&Fixture);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/StarterKill.rs",

		"pub fn Fn() {\n\tInitializeCocoon::Fn();\n}\n",
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Options);

	assert_eq!(Outcome.Counts().Error, 0, "{:?}", Outcome.Results);

	assert_eq!(Outcome.Counts().Warning, 1, "{:?}", Outcome.Results);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Check == "pending-patch"
				&& Each.Level == Report::Level::Warning
				&& Each.Detail.contains("StarterKill.rs")

				&& Each.Detail.contains("Restart_Extension_Host")
		}),

		"{:?}",

		Outcome.Results
	);

	let _ = std::fs::remove_file(Fixture.join(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/ExtensionHost/DebugServiceReload/Dispatch/Fn.rs",
	))
	.expect("remove migrated handler");

	let Missing = Run(&Options);

	assert_eq!(Missing.Counts().Error, 0, "{:?}", Missing.Results);

	assert_eq!(Missing.Counts().Warning, 2, "{:?}", Missing.Results);

	assert!(
		Missing.Results.iter().any(|Each| {
			Each.Check == "pending-patch"
				&& Each.Detail.contains("handler file not found")
		}),

		"{:?}",

		Missing.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

// ---------------------------------------------------------------------------
// Environment registry validator (contract.environment-registry)
// ---------------------------------------------------------------------------

#[test]
fn environment_registry_accepts_owner_reads_and_unique_rows() {

	use Check::Environment_Registry::Run;

	let Fixture = Scratch("environment-registry-fresh");

	Write_Fixture(
		&Fixture,

		"Substrate/Hosted/Source/Environment/Read.rs",

		"pub fn Read() -> Option<String> {\n\tstd::env::var(\"LAND_SAMPLE\").ok()\n}\n",
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Options);

	assert_eq!(Outcome.Counts().Error, 0, "{:?}", Outcome.Results);

	for Check_Name in ["registry-rows", "no-raw-environment-reads"] {
		assert!(
			Outcome.Results.iter().any(|Each| {
				Each.Check == Check_Name && Each.Level == Report::Level::Pass
			}),

			"missing pass `{Check_Name}`: {:?}",

			Outcome.Results
		);
	}

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn environment_registry_flags_new_raw_reads() {

	use Check::Environment_Registry::Run;

	let Fixture = Scratch("environment-registry-stale");

	Write_Fixture(
		&Fixture,

		"Element/NewArea/Source/Sample.rs",

		"pub fn Read() -> Option<String> {\n\tstd::env::var(\"LAND_NEW\").ok()\n}\n",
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

	assert_eq!(Errors.len(), 1, "{Errors:?}");

	// Generated accessor freshness is owned by CodegenCheck; the validator
	// must not carry a second freshness check.
	assert!(
		Outcome.Results.iter().all(|Each| {
			Each.Check != "generated-rust-fresh"
				&& Each.Check != "generated-typescript-fresh"
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-raw-environment-reads")

				&& Each.contains("Element/NewArea/Source/Sample.rs:2")

				&& Each.contains("env::var(")
		}),

		"{Errors:?}"
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn environment_registry_ratchets_known_areas_below_baseline() {

	use Check::Environment_Registry::Run;

	let Fixture = Scratch("environment-registry-ratchet");

	Write_Fixture(
		&Fixture,

		"Element/Rest/Source/Sample.ts",

		"export const First = process.env.LAND_ONE;\nexport const Second = process.env.LAND_TWO;\n",
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let At_Baseline = Run(&Options);

	assert_eq!(At_Baseline.Counts().Error, 0, "{:?}", At_Baseline.Results);

	assert!(
		At_Baseline.Results.iter().all(|Each| {
			!(Each.Check == "environment-raw-stale"
				&& Each.Detail.contains("Element/Rest"))
		}),

		"a baselined area at its recorded count must not be reported stale: {:?}",

		At_Baseline.Results
	);

	assert!(
		At_Baseline.Results.iter().any(|Each| {
			Each.Check == "environment-raw-baseline"
				&& Each.Level == Report::Level::Info
				&& Each.Detail.contains(
					"2 raw environment read(s) remain in 1 ratcheted area(s)",
				)
		}),

		"{:?}",

		At_Baseline.Results
	);

	Write_Fixture(
		&Fixture,

		"Element/Rest/Source/Sample.ts",

		"export const First = process.env.LAND_ONE;\n",
	);

	let Below_Baseline = Run(&Options);

	assert_eq!(
		Below_Baseline.Counts().Error,

		0,

		"{:?}",

		Below_Baseline.Results
	);

	assert!(
		Below_Baseline.Results.iter().any(|Each| {
			Each.Check == "environment-raw-stale"
				&& Each.Level == Report::Level::Info
				&& Each.Detail.contains(
					"Element/Rest: 1 raw environment read(s) remain, below the recorded baseline 2; lower the baseline to 1",
				)
		}),

		"{:?}",

		Below_Baseline.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

// ---------------------------------------------------------------------------
// Template::Profiles::Validate folded Presets/Icon checks
// ---------------------------------------------------------------------------

fn Write_Profile_Icon_Art(Root:&std::path::Path) {

	Write_Fixture(Root, "Element/Mountain/app-icon.svg", "<svg></svg>\n");

	Write_Fixture(
		Root,

		"Element/Mountain/app-icon-reactor.svg",

		"<svg></svg>\n",
	);
}

#[test]
fn template_profile_validation_folds_the_preset_and_icon_checks() {

	use LibraryMaintain::{
		Build::Resolution::Route::Table::Preset::TablePreset,
		Template::Profiles::Validate::{
			Validate_Cargo_Profile,
			Validate_Preset_Rows,
			Validate_Source_Tables,
		},
	};

	let Fixture = Scratch("template-profile-sources");

	Write_Profile_Icon_Art(&Fixture);

	Validate_Source_Tables(&Fixture)
		.expect("23 presets, 7 icon keys and both icon art files");

	std::fs::remove_file(Fixture.join("Element/Mountain/app-icon-reactor.svg"))
		.expect("remove reactor icon art");

	let Missing_Art = Validate_Source_Tables(&Fixture)
		.expect_err("missing icon art is refused");

	assert!(Missing_Art.contains("app-icon-reactor.svg"), "{Missing_Art}");

	let Row = |Name:String| TablePreset {
		Name,

		Shell:String::from("Tauri"),

		Workbench:String::from("Static"),

		ExtensionHost:String::from("CocoonNode"),

		Transport:String::from("TauriIPC"),

		Compile:String::from("Static"),
	};

	let mut Presets:Vec<TablePreset> =
		(0..22).map(|Index| Row(format!("Preset{Index}"))).collect();

	let Missing_Preset =
		Validate_Preset_Rows(&Presets).expect_err("22 presets are refused");

	assert!(
		Missing_Preset.contains("22") && Missing_Preset.contains("23"),

		"{Missing_Preset}"
	);

	Presets.push(Row(String::from("Preset22")));

	Validate_Preset_Rows(&Presets).expect("23 unique presets are accepted");

	Presets[0].Name = Presets[1].Name.clone();

	let Duplicate_Preset = Validate_Preset_Rows(&Presets)
		.expect_err("a duplicate preset name is refused");

	assert!(
		Duplicate_Preset.contains("declared more than once"),

		"{Duplicate_Preset}"
	);

	let Cargo_Profiles:BBTreeSet<String> =
		["dev", "release"].into_iter().map(str::to_string).collect();

	Validate_Cargo_Profile(
		"debug",

		"dev",

		Some("development"),

		&Cargo_Profiles,
	)
	.expect("declared Cargo profile and matching NODE_ENV");

	let Undeclared = Validate_Cargo_Profile(
		"debug",

		"custom",

		Some("development"),

		&Cargo_Profiles,
	)
	.expect_err("undeclared Cargo profile is refused");

	assert!(
		Undeclared.contains("not declared in root Cargo.toml"),

		"{Undeclared}"
	);

	let Wrong_Node_Environment = Validate_Cargo_Profile(
		"release",

		"release",

		Some("development"),

		&Cargo_Profiles,
	)
	.expect_err("NODE_ENV disagreeing with the Cargo profile is refused");

	assert!(
		Wrong_Node_Environment.contains("NODE_ENV"),

		"{Wrong_Node_Environment}"
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

// ---------------------------------------------------------------------------
// Build_Environment_Read_Check per-(Path, Key) exact ratchet negative control
// ---------------------------------------------------------------------------

#[test]
fn build_environment_read_ratchet_flags_unallowlisted_and_accepts_owner_reads()

{

	use LibraryMaintain::Gate::Check::Surface::Build_Environment_Read_Check::Check;

	let Fixture = Scratch("build-env-read-ratchet");

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Read.rs",

		"pub fn Read() -> Option<String> {\n\tstd::env::var(\"ProductFlavor\").ok()\n}\n",
	);

	let Findings = Check(&Fixture);

	assert!(
		Findings.iter().any(|Each| {
			Each.contains(
				"unallowlisted runtime read of build/profile env `ProductFlavor`",
			) && Each.contains("Element/Sample/Source/Read.rs")
		}),

		"{Findings:?}"
	);

	let Routed = Scratch("build-env-read-ratchet-routed");

	Write_Fixture(
		&Routed,

		"Element/Sample/Source/Read.rs",

		"pub fn Read() -> Option<String> {\n\tHosted::Environment::Read::String(\"ProductFlavor\")\n}\n",
	);

	let Routed_Findings = Check(&Routed);

	assert!(Routed_Findings.is_empty(), "{Routed_Findings:?}");

	let _ = std::fs::remove_dir_all(&Fixture);

	let _ = std::fs::remove_dir_all(&Routed);
}

// ---------------------------------------------------------------------------
// Verification-matrix gate-only rows: validator fixture tests (task-55)
// ---------------------------------------------------------------------------

#[test]
fn json_boundary_pattern_matches_segments_and_wildcards() {

	use Check::JSON_Boundary::Pattern_Matches;

	assert!(Pattern_Matches(
		"Element/Maintain/Configuration/Validate/**/*.json",

		"Element/Maintain/Configuration/Validate/Derivations.json"
	));

	assert!(Pattern_Matches(
		"Element/Maintain/Configuration/Validate/**/*.json",

		"Element/Maintain/Configuration/Validate/Baseline/shared-framework.json"
	));

	assert!(Pattern_Matches(
		"**/package.json",

		"Element/Sample/Source/Generated/package.json"
	));

	assert!(Pattern_Matches(
		"Element/**/Generated/**/*.certificate.json",

		"Element/Sky/Source/Generated/DTO/DTO.certificate.json"
	));

	assert!(!Pattern_Matches(
		"Element/**/Generated/**/*.certificate.json",

		"Element/Sky/Source/Generated/DTO/DTO.ts"
	));

	assert!(Pattern_Matches(
		"Element/Maintain/Model/*.json",

		"Element/Maintain/Model/Other.json"
	));

	assert!(!Pattern_Matches(
		"Element/Maintain/Model/*.json",

		"Element/Maintain/Other.json"
	));
}

#[test]
fn json_boundary_flags_new_internal_json_and_allows_fixtures_and_external_manifests()

 {

	use Check::JSON_Boundary::Run;

	let Fixture = Scratch("json-boundary");

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Generated/Data.json",

		"{}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Generated/package.json",

		"{}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Configuration/Validate/Derivations.json",

		"{}\n",
	);

	Write_Fixture(&Fixture, "Element/Maintain/Model/Other.json", "{}\n");

	Write_Fixture(
		&Fixture,

		".config/land/generated/Script.mjs",

		"console.log(1);\n",
	);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert_eq!(Errors.len(), 3, "{Errors:?}");

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-new-internal-json")

				&& Each.contains("Element/Sample/Source/Generated/Data.json")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-maintained-config-script")

				&& Each.contains(".config/land/generated/Script.mjs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-new-internal-json")

				&& Each.contains("Element/Maintain/Model/Other.json")
		}),

		"{Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| {
			Each.contains("Derivations.json") || Each.contains("package.json")
		}),

		"{Errors:?}"
	);

	assert!(
		!Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Warning
				&& Each.Check == "legacy-internal-json"
		}),

		"the removed generation-ledger JSON leaves no legacy internal JSON: {:?}",

		Outcome.Results
	);

	let Clean = Scratch("json-boundary-clean");

	Write_Fixture(
		&Clean,

		"Element/Sample/Source/Generated/package.json",

		"{}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Configuration/Validate/Derivations.json",

		"{}\n",
	);

	Write_Fixture(
		&Clean,

		".config/land/generated/Clean.ts",

		"export const Clean = 1;\n",
	);

	let Clean_Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Clean.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Clean_Outcome.Counts().Error, 0, "{:?}", Clean_Outcome.Results);

	assert!(Clean_Outcome.Results.iter().any(|Each| {
		Each.Level == Report::Level::Pass
			&& Each.Check == "no-new-internal-json"
	}));

	assert!(Clean_Outcome.Results.iter().any(|Each| {
		Each.Level == Report::Level::Pass
			&& Each.Check == "no-maintained-config-script"
	}));

	let _ = std::fs::remove_dir_all(&Fixture);

	let _ = std::fs::remove_dir_all(&Clean);
}

#[test]
fn port_channel_literals_flags_raw_literals_and_skips_tests_and_comments() {

	use Check::Port_Channel_Literals::Run;

	let Fixture = Scratch("port-channel");

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Endpoint.ts",

		"export const URL = \"ws://127.0.0.1:50051\";\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Channel.ts",

		"export const Name = \"cocoon:request\";\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Hosted/Source/Sample.rs",

		"pub const Port:&str = \"5051\";\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Clean.ts",

		"export const URL = \"http://example.test\";\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Comment.ts",

		"// 127.0.0.1:50051 cocoon:request\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Inline.rs",

		"pub fn Clean() {}\n\n#[cfg(test)]\nmod Test {\n\tconst Endpoint:&str = \"127.0.0.1:50052\";\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Test/Case.ts",

		"export const URL = \"ws://127.0.0.1:50053\";\n",
	);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert_eq!(Errors.len(), 3, "{Errors:?}");

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Sample/Source/Endpoint.ts:1")

				&& Each.contains("port `50051`")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Sample/Source/Channel.ts:1")

				&& Each.contains("channel `cocoon:`")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Substrate/Hosted/Source/Sample.rs:1")

				&& Each.contains("port `5051`")
		}),

		"{Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| {
			Each.contains("Clean.ts")

				|| Each.contains("Comment.ts")

				|| Each.contains("Inline.rs")

				|| Each.contains("Case.ts")
		}),

		"{Errors:?}"
	);

	let Clean = Scratch("port-channel-clean");

	Write_Fixture(
		&Clean,

		"Element/Sample/Source/Clean.ts",

		"export const URL = \"http://example.test\";\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Sample/Source/Comment.ts",

		"// 127.0.0.1:50051 cocoon:request\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Sample/Test/Case.ts",

		"export const URL = \"ws://127.0.0.1:50053\";\n",
	);

	let Clean_Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Clean.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Clean_Outcome.Counts().Error, 0, "{:?}", Clean_Outcome.Results);

	assert!(Clean_Outcome.Results.iter().any(|Each| {
		Each.Level == Report::Level::Pass
			&& Each.Check == "no-raw-port-channel-literals"
	}));

	let _ = std::fs::remove_dir_all(&Fixture);

	let _ = std::fs::remove_dir_all(&Clean);
}

#[test]
fn ownership_flags_declared_checked_in_output_missing_on_disk() {

	use LibraryMaintain::Ownership::{
		Check as Ownership_Check,
		Contract as Ownership_Contract,
	};

	let Fixture = Scratch("ownership-missing");

	let Ledger = LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		Schema:String::from("Land.Generation/1"),

		Generators:vec![LibraryMaintain::Registry::Ledger::Row::LedgerRowRow {
			ID:String::from("Maintain.Test.Missing"),

			Owner:String::from("Maintain"),

			Producer:String::from("Maintain Test"),

			Source:String::from(
				"Element/Maintain/Configuration/Source/Generator.rs",
			),

			Version:String::from("1"),

			Schema:String::from("Land.Test/1"),

			Regen:String::from("cargo run -q -p Maintain -- Test"),

			Policy:String::from("CheckedIn"),

			CertificatePolicy:String::from("GateOnly"),

			Status:String::from("Registered"),

			Model:String::from("test"),

			Inputs:vec![String::from(
				"Element/Maintain/Configuration/Source/Registry.rs",
			)],

			Outputs:vec![String::from(
				"Element/Sky/Source/Generated/Missing.ts",
			)],

			Renderer:String::from("Raw"),

			Effect:String::from("test"),

			Gate:String::from("Test"),

			..Default::default()
		}],

		..Default::default()
	};

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Configuration/Source/Generator.rs",

		"pub fn Run() {}\n",
	);

	let Findings = Ownership_Check::Findings_From(&Fixture, &Ledger)
		.expect("ownership findings");

	assert!(
		Findings.iter().any(|Each| {
			Each.Kind == Ownership_Contract::Finding_Missing_Artifact
				&& Each.Path == "Element/Sky/Source/Generated/Missing.ts"
				&& Each.Producer == "Maintain.Test.Missing"
				&& Each.Detail.contains(
					"declared checked-in output is missing; regenerate with \
					 `cargo run -q -p Maintain -- Test`",
				)
		}),

		"{Findings:?}"
	);

	assert!(
		Ownership_Check::Fn_From(&Fixture, &Ledger)
			.expect_err("missing declared output must block")
			.contains("MissingArtifact")
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/Missing.ts",

		"export const Missing = 1;\n",
	);

	let After = Ownership_Check::Findings_From(&Fixture, &Ledger)
		.expect("ownership findings after write");

	assert!(
		!After.iter().any(|Each| {
			Each.Kind == Ownership_Contract::Finding_Missing_Artifact
				&& Each.Path == "Element/Sky/Source/Generated/Missing.ts"
		}),

		"{After:?}"
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn workspace_topology_audit_flags_export_tsconfig_cargo_member_and_workspace_dependency_drift()

 {

	use ::WorkspaceTopology::{
		Check as Topology_Check,
		Collect as Topology_Collect,
		Contract as Topology_Contract,
		Model as Topology_Model,
		Owner as Topology_Owner,
	};

	let Fixture = Scratch("workspace-topology-drift");

	let Package_Spec = Topology_Owner::Packages
		.iter()
		.find(|Each| Each.Key == "Common")
		.expect("Common package declaration");

	let Export_Spec = Topology_Owner::Exports
		.iter()
		.find(|Each| Each.Package == "Common")
		.expect("Common export declaration");

	let Export = Topology_Model::Export_Rule {
		Package:Export_Spec.Package.to_string(),

		Subpath:Export_Spec.Subpath.to_string(),

		Types:Export_Spec.Types.to_string(),

		Default:Export_Spec.Default.to_string(),
	};

	let mut Map = Topology_Model::Map {
		Schema:Topology_Contract::Schema.to_string(),

		Generator:Topology_Contract::Generator.to_string(),

		Packages:vec![Topology_Model::Package {
			Key:Package_Spec.Key.to_string(),

			Name:Package_Spec.Name.to_string(),

			Version:Package_Spec.Version.to_string(),

			Directory:Package_Spec.Directory.to_string(),

			Manifest:Package_Spec.Manifest.to_string(),

			Private:Package_Spec.Private,
		}],

		Exports:vec![Export],

		Dependencies:Vec::new(),

		Pins:Vec::new(),

		Tsconfig_Paths:vec![Topology_Model::Tsconfig_Path {
			File:String::from("Element/Common/tsconfig.json"),

			Specifier:String::from("@common/*"),

			Target:String::from("./TypeScript/*"),
		}],

		Source_Aliases:Vec::new(),

		Crates:Vec::new(),

		Workspace_Dependencies:Vec::new(),

		Crate_Edges:Vec::new(),

		Findings:Vec::new(),
	};

	Write_Fixture(
		&Fixture,

		"Element/Common/package.json",

		"{\"name\":\"@codeeditorland/common\",\"exports\":{}}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Common/tsconfig.json",

		"{\"compilerOptions\":{\"paths\":{}}}\n",
	);

	Write_Fixture(
		&Fixture,

		"Cargo.toml",

		"[workspace]\nmembers = [\"Element/Ghost\"]\n\n[workspace.dependencies]\nGhost = { path = \"Element/Ghost\" }\n",
	);

	Topology_Collect::Audit(&Fixture, &mut Map);

	assert_eq!(
		Map.Finding_Count(Topology_Contract::Finding_Export_Drift),

		1,

		"{:?}",

		Map.Findings
	);

	assert_eq!(
		Map.Finding_Count(Topology_Contract::Finding_Tsconfig_Paths_Drift),

		1,

		"{:?}",

		Map.Findings
	);

	assert_eq!(
		Map.Finding_Count(Topology_Contract::Finding_Cargo_Members_Drift),

		1,

		"{:?}",

		Map.Findings
	);

	assert_eq!(
		Map.Finding_Count(
			Topology_Contract::Finding_Cargo_Workspace_Dependency_Drift
		),

		1,

		"{:?}",

		Map.Findings
	);

	assert_eq!(Map.Findings.len(), 4, "{:?}", Map.Findings);

	assert!(
		Map.Findings.iter().any(|Each| {
			Each.Kind == Topology_Contract::Finding_Export_Drift
				&& Each.Detail.contains(Topology_Contract::Regen_Command)
		}),

		"{:?}",

		Map.Findings
	);

	assert!(
		Map.Findings.iter().any(|Each| {
			Each.Kind == Topology_Contract::Finding_Tsconfig_Paths_Drift
				&& Each.Detail.contains(Topology_Contract::Regen_Command)
		}),

		"{:?}",

		Map.Findings
	);

	assert!(
		Map.Findings.iter().any(|Each| {
			Each.Kind == Topology_Contract::Finding_Cargo_Members_Drift
				&& Each.Detail.contains("extra=[Element/Ghost]")

				&& Each.Detail.contains(Topology_Contract::Regen_Command)
		}),

		"{:?}",

		Map.Findings
	);

	assert!(
		Map.Findings.iter().any(|Each| {
			Each.Kind
				== Topology_Contract::Finding_Cargo_Workspace_Dependency_Drift
				&& Each.Detail.contains(
					"unexpected internal workspace dependency `Ghost`",
				)
		}),

		"{:?}",

		Map.Findings
	);

	assert!(Topology_Check::Fn(&Fixture).is_err());

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn generator_scripts_flags_maintained_generators_and_wrappers_and_skips_generated_and_tests()

 {

	use Check::Generator_Scripts::Run;

	let Fixture = Scratch("generator-scripts-dirty");

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Generate.mjs",

		"#!/usr/bin/env node\nimport { writeFileSync } from \"node:fs\";\nwriteFileSync(\"x\", \"y\");\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Wrapper.mjs",

		"process.argv.slice(2);\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Generated/Out.mjs",

		"#!/usr/bin/env node\nwriteFileSync(\"x\", \"y\");\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Test/Case.mjs",

		"#!/usr/bin/env node\nwriteFileSync(\"x\", \"y\");\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Runtime.mjs",

		"// Generated by Rest\nwriteFileSync(\"x\", \"y\");\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Cocoon/Source/Smoke.mjs",

		"#!/usr/bin/env node\nconsole.log(\"smoke\");\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Plain.mjs",

		"export const Plain = 1;\n",
	);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert_eq!(Errors.len(), 2, "{Errors:?}");

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-maintained-generator-scripts")

				&& Each.contains("Element/Sample/Source/Generate.mjs")

				&& Each.contains(
					"move this generator/drift check into its Rust owner",
				)
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("no-maintained-script-wrappers")

				&& Each.contains("Element/Sample/Source/Wrapper.mjs")

				&& Each.contains(
					"move this launcher/runtime entry into its Rust owner",
				)
		}),

		"{Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| {
			Each.contains("Out.mjs")

				|| Each.contains("Case.mjs")

				|| Each.contains("Runtime.mjs")

				|| Each.contains("Smoke.mjs")

				|| Each.contains("Plain.mjs")
		}),

		"{Errors:?}"
	);

	let Clean = Scratch("generator-scripts-clean");

	Write_Fixture(
		&Clean,

		"Element/Sample/Source/Generated/Out.mjs",

		"#!/usr/bin/env node\nwriteFileSync(\"x\", \"y\");\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Sample/Source/Test/Case.mjs",

		"#!/usr/bin/env node\nwriteFileSync(\"x\", \"y\");\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Sample/Source/Runtime.mjs",

		"// Generated by Rest\nwriteFileSync(\"x\", \"y\");\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Cocoon/Source/Smoke.mjs",

		"#!/usr/bin/env node\nconsole.log(\"smoke\");\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Sample/Source/Plain.mjs",

		"export const Plain = 1;\n",
	);

	let Clean_Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Clean.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Clean_Outcome.Counts().Error, 0, "{:?}", Clean_Outcome.Results);

	assert!(Clean_Outcome.Results.iter().any(|Each| {
		Each.Level == Report::Level::Pass
			&& Each.Check == "no-maintained-generator-scripts"
	}));

	assert!(Clean_Outcome.Results.iter().any(|Each| {
		Each.Level == Report::Level::Pass
			&& Each.Check == "no-maintained-script-wrappers"
	}));

	let _ = std::fs::remove_dir_all(&Fixture);

	let _ = std::fs::remove_dir_all(&Clean);
}

#[test]
fn derivations_flags_missing_ledger_and_fact_problems() {

	use Check::Derivations::Run_With;

	let Fixture = Scratch("derivations");

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Configuration/Validate/Derivations.json",

		"{\n\t\"Schema\": 1,\n\t\"Facts\": {\n\t\t\"Directory\": \"Element/Rest/Generated/Fact\",\n\t\t\"Generator\": \"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact/FactTable/Tree.rs\",\n\t\t\"Meta\": \"meta.json\",\n\t\t\"MaxValueBytes\": 8388608\n\t},\n\t\"ProfileMatrix\": {\n\t\t\"Plan\": \"Target/Knowledge.redb#DerivedKnowledgeDCEPlan\",\n\t\t\"Descriptors\": \".config/land/generated/Profile_Descriptors.rs\",\n\t\t\"Pairings\": \".config/land/generated/pairings.toml\",\n\t\t\"MountainManifest\": \"Element/Mountain/Cargo.toml\"\n\t}\n}\n",
	);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run_With(&Options, None);

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("derivation catalog ledger")

				&& Each.contains("LedgerRowsMissing")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("fact snapshot")

				|| Each.contains("fact scan coverage")

				|| Each.contains("read fact")
		}),

		"{Errors:?}"
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn dto_contracts_accepts_minimal_manifest_and_flags_structural_violations() {

	use Check::DTO_Contracts::Run;

	// The Common family table and the Mountain classification tables are
	// compile-time typed owners: the live repository proves their rows resolve,
	// and an empty root proves a missing source or output is still flagged.
	let Outcome = Run(&Default_Options());

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check
					== "Common DTO family table is structurally valid and every generated output exists"
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check
					== "The Mountain DTO classification tables are valid, disjoint and every source path exists"
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		!Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& (Each.Check == "Common DTO manifest"
					|| Each.Check == "Mountain DTO manifest")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Info
				&& Each.Check == "Common DTO inventory"
				&& Each.Detail == "26 families, 52 generated outputs"
		}),

		"{:?}",

		Outcome.Results
	);

	let Empty = Scratch("dto-contracts-missing");

	let Missing = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Empty.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	let Errors:Vec<String> = Missing
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Common DTO manifest ::")

				&& Each.contains("does not exist")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Common DTO manifest ::")

				&& Each.contains("generated output")

				&& Each.contains("is missing")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Mountain DTO manifest ::")

				&& Each.contains("source file does not exist")
		}),

		"{Errors:?}"
	);

	let _ = std::fs::remove_dir_all(&Empty);
}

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

fn Shared_Framework_Baseline(Overrides:&[(&str, usize)]) -> String {

	use Check::Shared_Framework::Ratchet_Rules;

	let mut Rules = serde_json::Map::new();

	for Rule in Ratchet_Rules {
		let Count = Overrides
			.iter()
			.find(|(ID, _)| *ID == Rule.ID)
			.map(|(_, Count)| *Count)
			.unwrap_or(0);

		Rules.insert(Rule.ID.to_string(), serde_json::json!(Count));
	}

	serde_json::to_string(&serde_json::json!({
		"Policy": "removal-only",
		"Rules": serde_json::Value::Object(Rules),
		"Schema": 1
	}))
	.expect("baseline json")
}

#[test]
fn shared_framework_flags_fcd_placeholder_layering_and_ratchet_regressions() {

	use Check::Shared_Framework::{Baseline_Relative, Run};

	let Fixture = Scratch("shared-framework");

	Write_Fixture(&Fixture, Baseline_Relative, &Shared_Framework_Baseline(&[]));

	Write_Fixture(
		&Fixture,

		"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Table/Payload_Table.rs",

		"pub(crate) const Disabled:&[&str] = &[\"PartZIndex\"];\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Leak.rs",

		"pub fn Leak() {\n\tlet _ = reqwest::Client::new();\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Ignored.rs",

		"#[cfg(test)]\nmod Test {\n\tfn Leak() {\n\t\tlet _ = reqwest::Client::new();\n\t}\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Leak_Test.rs",

		"pub fn Leak() {\n\tlet _ = reqwest::Client::new();\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Note.md",

		"Legacy data lives in ~/.fcd/cache.\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Sample/Cargo.toml",

		"[package]\nname = \"Sample\"\n\n[dependencies]\nCommon = { path = \"Element/Common\" }\n",
	);

	Write_Fixture(
		&Fixture,

		"Cargo.toml",

		"[workspace]\nmembers = []\n\n[workspace.dependencies]\nCommon = { path = \"Element/Common\" }\n",
	);

	Write_Fixture(&Fixture, "Element/Sample/package.json", "{\n");

	Write_Fixture(
		&Fixture,

		".config/land/generated/Sample/Out.ts",

		"export const Out = 1; // TODO placeholder\n",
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
			Each.contains(".fcd reintroduced")

				&& Each.contains("Element/Sample/Source/Note.md:1")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("ratchet reqwest_client_new regressed")

				&& Each.contains("1 occurrence(s) > baseline 0")

				&& Each.contains("Element/Sample/Source/Leak.rs:2")
		}),

		"{Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| {
			Each.contains("Ignored.rs") || Each.contains("Leak_Test.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Substrate -> Element dependency")

				&& Each.contains("Substrate/Sample/Cargo.toml")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("invalid JSON manifest")

				&& Each.contains("Element/Sample/package.json")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("placeholder in generated artifact")

				&& Each.contains(".config/land/generated/Sample/Out.ts")
		}),

		"{Errors:?}"
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check
					== "PartZIndex remains in the disabled payload rewrite list"
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "ratchet hex_outside_hosted unchanged (0)"
		}),

		"{:?}",

		Outcome.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn shared_framework_update_baseline_locks_in_the_measured_counts() {

	use Check::Shared_Framework::{Baseline_Relative, Run};

	let Fixture = Scratch("shared-framework-update");

	Write_Fixture(
		&Fixture,

		"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Table/Payload_Table.rs",

		"pub(crate) const Disabled:&[&str] = &[\"PartZIndex\"];\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Leak.rs",

		"pub fn Leak() {\n\tlet _ = reqwest::Client::new();\n}\n",
	);

	let Updated = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Updated.Counts().Error, 0, "{:?}", Updated.Results);

	assert!(
		Updated.Results.iter().any(|Each| {
			Each.Level == Report::Level::Info
				&& Each.Check == "baseline updated"
				&& Each.Detail == Baseline_Relative
		}),

		"{:?}",

		Updated.Results
	);

	let Baseline:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Fixture.join(Baseline_Relative))
			.expect("baseline written"),
	)
	.expect("baseline json");

	assert_eq!(Baseline["Rules"]["reqwest_client_new"].as_u64(), Some(1));

	let Checked = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Checked.Counts().Error, 0, "{:?}", Checked.Results);

	assert!(
		Checked.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "ratchet reqwest_client_new unchanged (1)"
		}),

		"{:?}",

		Checked.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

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

#[test]
fn shared_framework_update_baseline_is_removal_only() {

	use Check::Shared_Framework::{Baseline_Relative, Run};

	let Fixture = Scratch("shared-framework-removal-only");

	Write_Fixture(
		&Fixture,

		"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Table/Payload_Table.rs",

		"pub(crate) const Disabled:&[&str] = &[\"PartZIndex\"];\n",
	);

	Write_Fixture(&Fixture, Baseline_Relative, &Shared_Framework_Baseline(&[]));

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Growth.rs",

		"pub fn Growth() {\n\tlet _ = reqwest::Client::new();\n\tstd::fs::write(\"a\", \"b\").unwrap();\n}\n",
	);

	let Growth = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	});

	let Growth_Errors:Vec<String> = Growth
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Growth_Errors.iter().any(|Each| {
			Each.contains("ratchet reqwest_client_new grew")

				&& Each.contains(
					"removal-only baseline refuses to raise an allowance",
				)
		}),

		"{Growth_Errors:?}"
	);

	assert!(
		Growth_Errors.iter().any(|Each| Each.contains("baseline not updated")),

		"{Growth_Errors:?}"
	);

	let Unchanged:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Fixture.join(Baseline_Relative))
			.expect("baseline present"),
	)
	.expect("baseline json");

	assert_eq!(Unchanged["Rules"]["reqwest_client_new"].as_u64(), Some(0));

	assert_eq!(Unchanged["Rules"]["direct_fs_write"].as_u64(), Some(0));

	// A reduction is accepted and locked in; existing allowances never rise.
	Write_Fixture(
		&Fixture,

		Baseline_Relative,

		&Shared_Framework_Baseline(&[
			("reqwest_client_new", 2),

			("direct_fs_write", 1),
		]),
	);

	let Reduced = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Reduced.Counts().Error, 0, "{:?}", Reduced.Results);

	let Locked:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Fixture.join(Baseline_Relative))
			.expect("baseline present"),
	)
	.expect("baseline json");

	assert_eq!(Locked["Rules"]["reqwest_client_new"].as_u64(), Some(1));

	assert_eq!(Locked["Rules"]["direct_fs_write"].as_u64(), Some(1));

	// A rule with no measured baseline entry is refused instead of added.
	Write_Fixture(
		&Fixture,

		Baseline_Relative,

		&serde_json::to_string(&serde_json::json!({
			"Policy": "removal-only",
			"Rules": { "reqwest_client_new": 1 },
			"Schema": 1
		}))
		.expect("baseline json"),
	);

	let Missing = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		Update_Baseline:true,
		..Options::ValidateModelOptionsRow::default()
	});

	let Missing_Errors:Vec<String> = Missing
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Missing_Errors.iter().any(|Each| {
			Each.contains("ratchet direct_fs_write is not in the baseline")
		}),

		"{Missing_Errors:?}"
	);

	assert!(
		Missing_Errors.iter().any(|Each| Each.contains("baseline not updated")),

		"{Missing_Errors:?}"
	);

	let Not_Added:serde_json::Value = serde_json::from_str(
		&std::fs::read_to_string(Fixture.join(Baseline_Relative))
			.expect("baseline present"),
	)
	.expect("baseline json");

	assert!(Not_Added["Rules"].get("direct_fs_write").is_none());

	let _ = std::fs::remove_dir_all(&Fixture);
}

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

#[test]
fn defines_flags_forbidden_client_environment_reads_and_missing_define_owners()

{

	use Check::Defines::Run;

	let Fixture = Scratch("defines");

	Write_Fixture(
		&Fixture,

		"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",

		&std::fs::read_to_string(Root().join(
			"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
		))
		.expect("real define table"),
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Runtime/Bad.ts",

		"export const One = process.env.LAND_ONE;\nexport const Two = import.meta.env.LAND_TWO;\nexport const Three = globalThis.__LandTiers;\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Runtime/Ok.ts",

		"export const Ok = import.meta.env.DEV;\n",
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
			Each.contains("read Wind Defines.ts")

				&& Each.contains(
					"Element/Wind/Source/Configuration/Defines.ts is missing",
				)
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("read Sky astro.config.ts")

				&& Each.contains("Element/Sky/astro.config.ts is missing")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("client runtime env access")

				&& Each.contains(
					"Element/Sky/Source/Runtime/Bad.ts:1 process.env read in a client runtime module",
				)
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("client runtime env access")

				&& Each.contains(
					"Element/Sky/Source/Runtime/Bad.ts:2 import.meta.env.LAND_TWO is not a build-time define",
				)
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("ungated __LandTiers runtime read")

				&& Each.contains("Element/Sky/Source/Runtime/Bad.ts:3")
		}),

		"{Errors:?}"
	);

	assert!(!Errors.iter().any(|Each| Each.contains("Ok.ts")), "{Errors:?}");

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn bundle_dce_flags_markers_and_budgets_in_built_assets() {

	use Check::Bundle_DCE::Run;

	let Fixture = Scratch("bundle-dce");

	Write_Fixture(
		&Fixture,

		"Element/Sky/Target/Static/App.js",

		"console.log(process.env.LAND);\nconst Value = import.meta.env.LAND;\n",
	);

	let Default = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Default.Counts().Error, 0, "{:?}", Default.Results);

	assert!(
		Default.Results.iter().any(|Each| {
			Each.Level == Report::Level::Warning
				&& Each.Check
					== "DCE marker survives in bundle (may be a debug build)"
				&& Each.Detail.contains("process_env_in_client")
		}),

		"{:?}",

		Default.Results
	);

	assert!(
		Default.Results.iter().any(|Each| {
			Each.Level == Report::Level::Warning
				&& Each.Check
					== "DCE marker survives in bundle (may be a debug build)"
				&& Each.Detail.contains("unresolved_import_meta_env")
		}),

		"{:?}",

		Default.Results
	);

	let Strict = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		Strict:true,
		Max_Total_Bytes:Some(String::from("1")),
		Max_File_Bytes:Some(String::from("1")),
		..Options::ValidateModelOptionsRow::default()
	});

	let Errors:Vec<String> = Strict
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("bundle total budget")

				&& Each.contains("> budget 1 bytes")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("bundle per-file budget")

				&& Each.contains("Element/Sky/Target/Static/App.js")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("DCE marker survives in bundle")

				&& Each.contains("process_env_in_client")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("DCE marker survives in bundle")

				&& Each.contains("unresolved_import_meta_env")
		}),

		"{Errors:?}"
	);

	let Required = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		Directory:Some(String::from("Element/Missing/Static")),
		Require:true,
		..Options::ValidateModelOptionsRow::default()
	});

	assert!(
		Required.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "built Sky/Rest Static output"
				&& Each.Detail.contains("--Require was set")
		}),

		"{:?}",

		Required.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn acronym_naming_rejects_triple_colon_in_rust_code_but_allows_literals() {

	use Check::Acronym_Naming::{Baseline_Relative, Counts, Run, Scan_Text};

	let mut Counts = Counts::default();

	Scan_Text(
		"Element/Example/Source/Library.rs",

		"struct Row { Field:::Crate::Path }\nconst Regex:&str = r\"(?:::Fn)?\";\nconst Text:&str = \"Field:::Crate\";\n// Field:::Crate in comment\n",

		&mut Counts,
	);

	let Sites = Counts
		.Corrupted_Paths
		.get("Element/Example/Source/Library.rs")
		.expect("corrupted path site");

	assert_eq!(
		Sites,

		&vec![String::from("Element/Example/Source/Library.rs:1")]
	);

	let Fixture = Scratch("triple-colon");

	Write_Fixture(
		&Fixture,

		"Element/Example/Source/Library.rs",

		"struct Row { Field:::Crate::Path }\nconst Regex:&str = r\"(?:::Fn)?\";\nconst Text:&str = \"Field:::Crate\";\n// Field:::Crate in comment\n",
	);

	Write_Fixture(&Fixture, Baseline_Relative, r#"{"Schema":2,"Words":[]}"#);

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

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("invalid triple-colon token")

				&& Each.contains("Element/Example/Source/Library.rs:1")
		}),

		"{Errors:?}"
	);

	assert_eq!(Errors.len(), 1, "{Errors:?}");

	let Clean = Scratch("triple-colon-clean");

	Write_Fixture(
		&Clean,

		"Element/Example/Source/Literals.rs",

		"const Regex:&str = r\"(?:::Fn)?\";\nconst Text:&str = \"Field:::Crate\";\n// Field:::Crate in comment\n",
	);

	Write_Fixture(&Clean, Baseline_Relative, r#"{"Schema":2,"Words":[]}"#);

	let Clean_Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Clean.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Clean_Outcome.Counts().Error, 0, "{:?}", Clean_Outcome.Results);

	let _ = std::fs::remove_dir_all(&Fixture);

	let _ = std::fs::remove_dir_all(&Clean);
}

// ---------------------------------------------------------------------------
// Tauri configuration and session-scope negative controls
// ---------------------------------------------------------------------------

#[test]
fn tauri_configuration_workspace_inheritance_requires_default_features_false() {

	use Check::Tauri_Config::Run;

	let Fixture = Scratch("tauri-configuration");

	let Required_Features = "[\"common-controls-v6\", \"custom-protocol\", \"image-png\", \"tray-icon\", \"wry\"]";

	let Write_Manifest = |Member_Default_Features:&str| {
		Write_Fixture(
			&Fixture,

			"Element/Mountain/Cargo.toml",

			&format!(
				"[package]\nname = \"Mountain\"\nversion = \"0.1.0\"\n\n[dependencies]\ntauri = {{ workspace = true{Member_Default_Features}, features = {Required_Features} }}\n\n[features]\ndefault = []\n"
			),
		);
	};

	let Write_Root = |Root_Tauri:&str| {
		Write_Fixture(
			&Fixture,

			"Cargo.toml",

			&format!("[workspace.dependencies]\n{Root_Tauri}\n"),
		);
	};

	Write_Fixture(
		&Fixture,

		"Dependency/Tauri/Dependency/Tauri/crates/tauri/Cargo.toml",

		"[package]\nname = \"tauri\"\nversion = \"2.0.0\"\n\n[features]\ncommon-controls-v6 = []\ncustom-protocol = []\nimage-png = []\ntray-icon = []\nwry = []\n",
	);

	for Relative in [
		"Element/Mountain/tauri.conf.json",

		"Element/Mountain/tauri.conf.prod.json",

		"Element/Mountain/tauri.microsoftstore.conf.json",
	] {
		Write_Fixture(
			&Fixture,

			Relative,

			"{\"app\":{},\"build\":{},\"bundle\":{},\"identifier\":\"land.mountain\",\"productName\":\"Mountain\",\"version\":\"0.1.0\"}\n",
		);
	}

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Check_Name = "Mountain's tauri dependency disables default features (keeps dynamic-acl out)";

	let Row = |Outcome:&Report::Report| {
		Outcome
			.Results
			.iter()
			.find(|Each| Each.Check == Check_Name)
			.cloned()
			.expect("default-features check row")
	};

	// workspace = true inherits false from [workspace.dependencies] tauri.
	Write_Root("tauri = { version = \"2\", default-features = false }");

	Write_Manifest("");

	let Inherited_False = Run(&Options);

	assert_eq!(
		Inherited_False.Counts().Error,

		0,

		"{:?}",

		Inherited_False.Results
	);

	let Inherited_False_Row = Row(&Inherited_False);

	assert_eq!(Inherited_False_Row.Level, Report::Level::Pass);

	assert!(
		Inherited_False_Row.Detail.contains(
			"default-features=false (inherited from workspace.dependencies.tauri)"
		),

		"{}",

		Inherited_False_Row.Detail
	);

	// workspace = true inherits true from [workspace.dependencies] tauri.
	Write_Root("tauri = { version = \"2\", default-features = true }");

	let Inherited_True = Run(&Options);

	assert_eq!(
		Inherited_True.Counts().Error,

		1,

		"{:?}",

		Inherited_True.Results
	);

	let Inherited_True_Row = Row(&Inherited_True);

	assert_eq!(Inherited_True_Row.Level, Report::Level::Error);

	assert!(
		Inherited_True_Row.Detail.contains(
			"default-features=true (inherited from workspace.dependencies.tauri)"
		),

		"{}",

		Inherited_True_Row.Detail
	);

	// An absent workspace default-features is undefined and fails the check.
	Write_Root("tauri = { version = \"2\" }");

	let Inherited_Absent = Run(&Options);

	assert_eq!(
		Inherited_Absent.Counts().Error,

		1,

		"{:?}",

		Inherited_Absent.Results
	);

	let Inherited_Absent_Row = Row(&Inherited_Absent);

	assert_eq!(Inherited_Absent_Row.Level, Report::Level::Error);

	assert!(
		Inherited_Absent_Row.Detail.contains(
			"default-features=undefined (inherited from workspace.dependencies.tauri)"
		),

		"{}",

		Inherited_Absent_Row.Detail
	);

	// An explicit member default-features = false wins over a true workspace
	// value.
	Write_Root("tauri = { version = \"2\", default-features = true }");

	Write_Manifest(", default-features = false");

	let Explicit_False = Run(&Options);

	assert_eq!(
		Explicit_False.Counts().Error,

		0,

		"{:?}",

		Explicit_False.Results
	);

	let Explicit_False_Row = Row(&Explicit_False);

	assert_eq!(Explicit_False_Row.Level, Report::Level::Pass);

	assert!(
		Explicit_False_Row.Detail.contains("default-features=false")
			&& !Explicit_False_Row
				.Detail
				.contains("inherited from workspace.dependencies.tauri"),

		"{}",

		Explicit_False_Row.Detail
	);

	// An explicit member default-features = true wins over a false workspace
	// value.
	Write_Root("tauri = { version = \"2\", default-features = false }");

	Write_Manifest(", default-features = true");

	let Explicit_True = Run(&Options);

	assert_eq!(Explicit_True.Counts().Error, 1, "{:?}", Explicit_True.Results);

	let Explicit_True_Row = Row(&Explicit_True);

	assert_eq!(Explicit_True_Row.Level, Report::Level::Error);

	assert!(
		Explicit_True_Row.Detail.contains("default-features=true")
			&& !Explicit_True_Row
				.Detail
				.contains("inherited from workspace.dependencies.tauri"),

		"{}",

		Explicit_True_Row.Detail
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn session_scope_requires_registered_scope_usage_and_flags_unregistered_maps() {

	use Check::Session_Scope::Run;

	let Fixture = Scratch("session-scope");

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Owner =
		"Element/Cocoon/Source/Protocol/Ownership/ExtHostFrameOwnership.ts";

	// The migrated owner keeps CreateSessionScope and holds no module-level
	// map.
	Write_Fixture(&Fixture, Owner, &Read(Owner));

	let Migrated = Run(&Options);

	let Owner_Errors:Vec<String> = Migrated
		.Results
		.iter()
		.filter(|Each| {
			Each.Level == Report::Level::Error && Each.Detail.contains(Owner)
		})
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(Owner_Errors.is_empty(), "{Owner_Errors:?}");

	assert!(
		Migrated.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "no-unregistered-session-maps"
		}),

		"{:?}",

		Migrated.Results
	);

	// The deleted Legacy_Files row leaves no stale ratchet note for the owner.
	assert!(
		!Migrated.Results.iter().any(|Each| {
			Each.Check == "legacy-session-maps-stale"
				&& Each.Detail.contains(Owner)
		}),

		"{:?}",

		Migrated.Results
	);

	// Losing the shared scope usage from a registered owner is an Error.
	Write_Fixture(&Fixture, Owner, "export const Detached = 1;\n");

	let Missing = Run(&Options);

	assert!(
		Missing.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "session-scope-registration-missing"
				&& Each.Detail.contains(Owner)

				&& Each.Detail.contains("CreateSessionScope")
		}),

		"{:?}",

		Missing.Results
	);

	// Fresh module-level Map/Set declarations in a scanned root are reported
	// per line; the migrated owner is no longer on the Legacy_Files ratchet.
	let Fresh =
		"Element/Cocoon/Source/Protocol/Ownership/FreshOwnershipState.ts";

	Write_Fixture(
		&Fixture,

		Fresh,

		"const FreshHandles = new Map<string, number>();\nconst FreshWithheld = new Set<number>();\n",
	);

	Write_Fixture(
		&Fixture,

		Owner,

		"const SuppressedHandles = new Map<string, Set<number>>();\n",
	);

	let Unregistered = Run(&Options);

	let Hits:Vec<&Report::Result> = Unregistered
		.Results
		.iter()
		.filter(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "no-unregistered-session-maps"
		})
		.collect();

	for Expected in [
		"FreshOwnershipState.ts:1:",

		"FreshOwnershipState.ts:2:",

		"ExtHostFrameOwnership.ts:1:",
	] {
		assert!(
			Hits.iter().any(|Each| {
				Each.Detail.contains(Expected)

					&& Each.Detail.contains("is not registered session state")
			}),

			"{Expected} missing from {:?}",

			Hits.iter().map(|Each| &Each.Detail).collect::<Vec<_>>()
		);
	}

	assert!(
		!Hits.iter().any(|Each| {
			Each.Detail.contains("exceeds the recorded legacy ratchet")
		}),

		"{:?}",

		Hits.iter().map(|Each| &Each.Detail).collect::<Vec<_>>()
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn impact_selection_changed_and_unchanged_modes_are_deterministic() {

	let Request =
		Select::Request { Changed:true, ..Select::Request::default() };

	let Unchanged = Select::Build_With_Changed(&Root(), &Request, Vec::new())
		.expect("unchanged plan");

	assert_eq!(Unchanged.Mode, Select::Mode::Unchanged);

	assert!(Unchanged.Validators.is_empty());

	assert!(Unchanged.Gates.is_empty());

	let Changed = Select::Build_With_Changed(
		&Root(),

		&Request,

		vec![String::from(
			"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",
		)],
	)
	.expect("changed plan");

	assert_eq!(Changed.Mode, Select::Mode::Selected);

	assert!(
		Changed.Validators.iter().any(|Each| Each.Name == "silent-failure"),

		"{:?}",

		Changed.Validators
	);

	assert!(Changed.Validators.iter().all(|Each| !Each.Reasons.is_empty()));
}

// ---------------------------------------------------------------------------
// Incremental verification outcome cache (Validate::Incremental)
// ---------------------------------------------------------------------------

const CACHE_INPUTS:&[::GeneratorRegistry::Input_Declaration] =
	&[::GeneratorRegistry::Declare_File("Source/Input.txt")];

const CACHE_CONFIG:&[(&str, &str)] =
	&[("stage", "maintain-gate"), ("gate", "check")];

#[test]
fn incremental_outcome_cache_hits_unchanged_and_invalidates_on_input_change() {

	let Fixture = Scratch("incremental-cache-input");

	Write_Fixture(&Fixture, "Source/Input.txt", "one\n");

	let Identity = Incremental::Identity(
		&Fixture,

		Incremental::Stage_Gate,

		"SampleCheck",

		CACHE_INPUTS,

		CACHE_CONFIG,
	)
	.expect("identity");

	let Probe = Incremental::Probe(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"SampleCheck",
	);

	assert!(!Probe.Is_Hit());

	assert_eq!(Probe.Why(), Hosted::Stage::Why_Rebuilt::Cold);

	assert!(Incremental::Record(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"SampleCheck",
	));

	let Hit = Incremental::Probe(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"SampleCheck",
	);

	assert!(Hit.Is_Hit());

	assert_eq!(Hit.Cache(), Hosted::Stage::Cache_Status::Hit);

	Write_Fixture(&Fixture, "Source/Input.txt", "two\n");

	let Changed = Incremental::Identity(
		&Fixture,

		Incremental::Stage_Gate,

		"SampleCheck",

		CACHE_INPUTS,

		CACHE_CONFIG,
	)
	.expect("identity");

	assert_ne!(Identity.Input_Digest, Changed.Input_Digest);

	let Miss = Incremental::Probe(
		&Fixture,

		&Changed,

		Incremental::Stage_Gate,

		"SampleCheck",
	);

	assert!(!Miss.Is_Hit());

	assert_eq!(Miss.Why(), Hosted::Stage::Why_Rebuilt::Input_Changed);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn incremental_outcome_cache_invalidates_on_owner_generator_and_configuration_change()

 {

	let Fixture = Scratch("incremental-cache-identity");

	Write_Fixture(&Fixture, "Source/Input.txt", "one\n");

	let Base = Incremental::Identity_From_Digests(
		Incremental::Namespace_Gate,

		Incremental::Stage_Gate,

		"OwnerSample",

		"input-digest",

		"owner-digest",

		"generator-digest",

		"configuration-digest",
	)
	.expect("identity");

	assert!(Incremental::Record(
		&Fixture,

		&Base,

		Incremental::Stage_Gate,

		"OwnerSample",
	));

	let Owner_Changed = Incremental::Identity_From_Digests(
		Incremental::Namespace_Gate,

		Incremental::Stage_Gate,

		"OwnerSample",

		"input-digest",

		"owner-changed",

		"generator-digest",

		"configuration-digest",
	)
	.expect("identity");

	let Owner_Miss = Incremental::Probe(
		&Fixture,

		&Owner_Changed,

		Incremental::Stage_Gate,

		"OwnerSample",
	);

	assert!(!Owner_Miss.Is_Hit());

	assert_eq!(Owner_Miss.Why(), Hosted::Stage::Why_Rebuilt::Input_Changed);

	let Generator_Changed = Incremental::Identity_From_Digests(
		Incremental::Namespace_Gate,

		Incremental::Stage_Gate,

		"OwnerSample",

		"input-digest",

		"owner-digest",

		"generator-changed",

		"configuration-digest",
	)
	.expect("identity");

	let Generator_Miss = Incremental::Probe(
		&Fixture,

		&Generator_Changed,

		Incremental::Stage_Gate,

		"OwnerSample",
	);

	assert!(!Generator_Miss.Is_Hit());

	assert_eq!(
		Generator_Miss.Why(),

		Hosted::Stage::Why_Rebuilt::Generator_Changed
	);

	let Configuration_Changed = Incremental::Identity_From_Digests(
		Incremental::Namespace_Gate,

		Incremental::Stage_Gate,

		"OwnerSample",

		"input-digest",

		"owner-digest",

		"generator-digest",

		"configuration-changed",
	)
	.expect("identity");

	let Configuration_Miss = Incremental::Probe(
		&Fixture,

		&Configuration_Changed,

		Incremental::Stage_Gate,

		"OwnerSample",
	);

	assert!(!Configuration_Miss.Is_Hit());

	assert_eq!(
		Configuration_Miss.Why(),

		Hosted::Stage::Why_Rebuilt::Configuration_Changed
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn incremental_owner_digest_resolves_registered_roots_and_refuses_unknown() {

	let Owner = [::GeneratorRegistry::Declare_Owner("Exchange")];

	let Digest =
		Incremental::Owner_Digest(&Root(), &Owner).expect("owner digest");

	assert_eq!(Digest.len(), 64);

	let Unknown = [::GeneratorRegistry::Declare_Owner("Missing")];

	assert!(Incremental::Owner_Digest(&Root(), &Unknown).is_err());

	let Symbolic = [::GeneratorRegistry::Declare_File("SOME_SYMBOLIC_VALUE")];

	assert!(
		Incremental::Identity(
			&Root(),

			Incremental::Stage_Gate,

			"SymbolicCheck",

			&Symbolic,

			CACHE_CONFIG,
		)
		.is_err()
	);
}

#[test]
fn incremental_report_cache_replays_exact_rows_and_invalidates_on_input_change()

{

	let Fixture = Scratch("incremental-cache-report");

	Write_Fixture(&Fixture, "Source/Input.txt", "one\n");

	let Identity = Incremental::Identity(
		&Fixture,

		Incremental::Stage_Validate,

		"sample-validator",

		CACHE_INPUTS,

		CACHE_CONFIG,
	)
	.expect("identity");

	let Report = Report::Report {
		Name:String::from("sample-validator"),

		Results:vec![
			Report::Result {
				Check:String::from("sample"),

				Detail:String::from("ok"),

				Level:Report::Level::Pass,
			},

			Report::Result {
				Check:String::from("note"),

				Detail:String::from("info"),

				Level:Report::Level::Info,
			},
		],
	};

	let Probe = Incremental::Probe_Report(
		&Fixture,

		&Identity,

		Incremental::Stage_Validate,

		"sample-validator",
	);

	assert!(!Probe.Is_Hit());

	assert!(Incremental::Record_Report(
		&Fixture,

		&Identity,

		Incremental::Stage_Validate,

		"sample-validator",

		&Report,
	));

	let Hit = Incremental::Probe_Report(
		&Fixture,

		&Identity,

		Incremental::Stage_Validate,

		"sample-validator",
	);

	assert!(Hit.Is_Hit());

	let Replayed =
		Incremental::Read_Report(&Fixture, &Hit).expect("report replay");

	assert_eq!(Replayed, Report);

	assert_eq!(
		Incremental::Decode_Report(&Incremental::Encode_Report(&Report)),

		Some(Report.clone())
	);

	Write_Fixture(&Fixture, "Source/Input.txt", "two\n");

	let Changed = Incremental::Identity(
		&Fixture,

		Incremental::Stage_Validate,

		"sample-validator",

		CACHE_INPUTS,

		CACHE_CONFIG,
	)
	.expect("identity");

	let Miss = Incremental::Probe_Report(
		&Fixture,

		&Changed,

		Incremental::Stage_Validate,

		"sample-validator",
	);

	assert!(!Miss.Is_Hit());

	assert_eq!(Miss.Why(), Hosted::Stage::Why_Rebuilt::Input_Changed);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn incremental_gate_identity_includes_related_ledger_outputs() {

	let Outputs = Incremental::Related_Outputs("CodegenCheck");

	assert!(!Outputs.is_empty());

	assert!(
		Outputs
			.iter()
			.all(|Each| !Each.contains('#') && !Each.starts_with("Target/"))
	);

	let Related_Inputs = Incremental::Related_Inputs("CodegenCheck");

	assert!(!Related_Inputs.is_empty());

	let Inputs = Incremental::Declared_Inputs_With_Outputs("CodegenCheck", &[]);

	assert!(Inputs.iter().any(|Each| {
		Each.Kind == ::GeneratorRegistry::Input_Kind::File
			&& Outputs.iter().any(|Output| *Output == Each.Value)
	}));

	assert!(Inputs.iter().any(|Each| {
		Each.Kind == ::GeneratorRegistry::Input_Kind::File
			&& Related_Inputs.iter().any(|Input| *Input == Each.Value)
	}));

	assert_eq!(Incremental::Namespace_Of("Maintain.Gate"), "maintain-gate");

	assert_eq!(
		Incremental::Namespace_Of("Maintain.Validate"),

		"maintain-validate"
	);

	assert_eq!(Incremental::Namespace_Of("Regenerate"), "maintain-regenerate");
}

#[test]
fn incremental_outcome_cache_records_only_passes() {

	let Fixture = Scratch("incremental-cache-pass-only");

	Write_Fixture(&Fixture, "Source/Input.txt", "one\n");

	let Identity = Incremental::Identity(
		&Fixture,

		Incremental::Stage_Gate,

		"FailingCheck",

		CACHE_INPUTS,

		CACHE_CONFIG,
	)
	.expect("identity");

	let First = Incremental::Probe(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"FailingCheck",
	);

	assert!(!First.Is_Hit());

	let Second = Incremental::Probe(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"FailingCheck",
	);

	assert!(!Second.Is_Hit());

	assert_eq!(Second.Why(), Hosted::Stage::Why_Rebuilt::Cold);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn bbtree_adoption_scan_text_ignores_comments_and_literals() {

	use Check::BBTree_Adoption::Scan_Text;

	let Source = "// HashMap<BTreeMap>\n/* BTreeSet /* HashSet */ */\nconst Text:&str = \"BTreeMap HashMap\";\nconst Raw:&str = r#\"BTreeSet HashSet\"#;\nconst Quote:char = '\"';\nfn Fn<'a>(Value:&'a str) -> &'a str {\n\tlet _ = MyHashMap;\n\tlet _ = bbtree::unsync::BBTreeMap::new();\n\tlet _ = std::collections::HashMap::<String, String>::new();\n\tValue\n}\n";

	let Hits = Scan_Text(Source);

	assert_eq!(Hits.len(), 1, "{Hits:?}");

	assert_eq!(Hits[0].Line, 9);

	assert_eq!(Hits[0].Name, "HashMap");
}

#[test]
fn bbtree_adoption_flags_std_maps_and_allows_bbtree_and_strings() {

	use Check::BBTree_Adoption::Run;

	let Fixture = Scratch("bbtree-adoption");

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Bad.rs",

		"use std::collections::HashMap;\n\nfn Fn() {\n\tlet mut Map:HashMap<String, String> = HashMap::new();\n\tMap.insert(String::from(\"a\"), String::from(\"b\"));\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Import_Only.rs",

		"use std::collections::{BTreeMap, BTreeSet};\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Sample/Source/Good.rs",

		"use bbtree::unsync::{BBTreeMap, BBTreeSet};\n\nfn Fn() {\n\tlet mut Map:BBTreeMap<String, String> = BBTreeMap::new();\n\tlet mut Set:BBTreeSet<String> = BBTreeSet::new();\n\tMap.remove(\"a\");\n\tSet.insert(String::from(\"b\"));\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/Configuration/Source/Policy/Registry.rs",

		"#[derive(Default)]\npub struct Row {\n\t#[schemars(with = \"std::collections::BTreeMap<String, String>\")]\n\tpub EffectiveLatest:bbtree::unsync::BBTreeMap<String, String>,\n}\nconst Tokens:&[&str] = &[\"HashMap::is_empty\", \"std::collections::BTreeMap\"];\n// HashMap and BTreeSet in prose are ignored.\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Source/Template.rs",

		"const Template:&str = \"pub fn Fn() -> std::collections::BTreeMap<String, String> { Default::default() }\";\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Configuration/Generated/Stale.rs",

		"pub fn Fn() -> std::collections::BTreeMap<String, String> { Default::default() }\n",
	);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert_eq!(Errors.len(), 7, "{Errors:?}");

	assert!(
		Errors.iter().any(|Each| Each.contains("Element/Sample/Source/Bad.rs")
			&& Each.contains("HashMap")
			&& Each.contains("BBTreeMap")),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("Element/Sample/Source/Import_Only.rs")
			&& Each.contains("BTreeMap")),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("Element/Sample/Source/Import_Only.rs")
			&& Each.contains("BTreeSet")),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("Element/Sample/Source/Template.rs")
			&& Each.contains("no-generated-template-std-map")
			&& Each.contains("BTreeMap")
			&& Each.contains("BBTreeMap")),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("Element/Sample/Configuration/Generated/Stale.rs")
			&& Each.contains("no-generated-std-map")
			&& Each.contains("BTreeMap")
			&& Each.contains("BBTreeMap")),

		"{Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Policy/Registry.rs")
			|| Each.contains("Good.rs")),

		"{Errors:?}"
	);

	let Clean = Scratch("bbtree-adoption-clean");

	Write_Fixture(
		&Clean,

		"Element/Sample/Source/Good.rs",

		"use bbtree::unsync::BBTreeMap;\n\npub fn Fn() -> BBTreeMap<String, String> { BBTreeMap::new() }\n",
	);

	let Clean_Options = Options::ValidateModelOptionsRow {
		Root:Some(Clean.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Clean_Outcome = Run(&Clean_Options);

	assert_eq!(Clean_Outcome.Counts().Error, 0, "{:?}", Clean_Outcome.Results);

	assert!(
		Clean_Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "no-std-map-collection"
		}),

		"{:?}",

		Clean_Outcome.Results
	);

	assert!(
		Clean_Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "no-generated-template-std-map"
		}),

		"{:?}",

		Clean_Outcome.Results
	);

	assert!(
		Clean_Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "no-generated-std-map"
		}),

		"{:?}",

		Clean_Outcome.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);

	let _ = std::fs::remove_dir_all(&Clean);
}

#[test]
fn bbtree_adoption_template_scan_flags_std_map_injection() {

	use Check::BBTree_Adoption::Scan_Templates;

	let Source = "const A:&str = \"pub fn Fn() -> std::collections::BTreeMap<String, String> { Default::default() }\";\nconst B:&str = r#\"use std::collections::{BTreeMap, BTreeSet};\n\"#;\nconst C:&str = \"use bbtree::unsync::{BBTreeMap, BBTreeSet};\";\nconst D:&str = \"HashMap\";\n";

	let Hits = Scan_Templates(Source);

	assert!(
		Hits.iter().any(|Each| Each.Name == "BTreeMap" && Each.Line == 1),

		"{Hits:?}"
	);

	assert!(Hits.iter().any(|Each| Each.Name == "BTreeSet"), "{Hits:?}");

	assert!(!Hits.iter().any(|Each| Each.Name == "HashMap"), "{Hits:?}");

	assert!(!Hits.iter().any(|Each| Each.Name == "BBTreeMap"), "{Hits:?}");
}

#[test]
fn bbtree_adoption_generated_artifact_scan_flags_std_maps() {

	use Check::BBTree_Adoption::Run;

	let Fixture = Scratch("bbtree-adoption-generated");

	Write_Fixture(
		&Fixture,

		"Element/Sample/Configuration/Generated/Stale.rs",

		"pub fn Fn() -> std::collections::BTreeMap<String, String> { Default::default() }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Configuration/Generated/Fresh.rs",

		"pub fn Fn() -> bbtree::unsync::BBTreeMap<String, String> { bbtree::unsync::BBTreeMap::new() }\n",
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

	assert_eq!(Errors.len(), 1, "{Errors:?}");

	assert!(
		Errors[0].contains("no-generated-std-map")
			&& Errors[0].contains("Stale.rs")
			&& Errors[0].contains("BTreeMap")
			&& Errors[0].contains("BBTreeMap"),

		"{Errors:?}"
	);

	assert!(!Errors[0].contains("Fresh.rs"), "{Errors:?}");

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "no-std-map-collection"
		}),

		"{:?}",

		Outcome.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn bbtree_ordering_and_serde_match_std_btree_map_and_set() {

	let Pairs = [
		("b".to_string(), 2u32),

		("a".to_string(), 1),

		("b".to_string(), 3),
	];

	let Ours:BBTreeMap<String, u32> = Pairs.iter().cloned().collect();

	assert_eq!(
		Ours.iter()
			.map(|(Key, Value)| (Key.as_str(), *Value))
			.collect::<Vec<_>>(),

		vec![("a", 1), ("b", 3)]
	);

	assert_eq!(
		serde_json::to_string(&Ours).expect("ours json"),

		"{\"a\":1,\"b\":3}"
	);

	let Round:BBTreeMap<String, u32> =
		serde_json::from_str("{\"b\":3,\"a\":1}").expect("round trip map");

	assert!(Round.iter().eq(Ours.iter()));

	let Set_Pairs = ["b".to_string(), "a".to_string(), "b".to_string()];

	let Ours_Set:BBTreeSet<String> = Set_Pairs.iter().cloned().collect();

	assert_eq!(
		Ours_Set.iter().map(String::as_str).collect::<Vec<_>>(),

		vec!["a", "b"]
	);

	assert_eq!(
		serde_json::to_string(&Ours_Set).expect("ours set json"),

		"[\"a\",\"b\"]"
	);

	let Round_Set:BBTreeSet<String> =
		serde_json::from_str("[\"b\",\"a\",\"b\"]").expect("round trip set");

	assert!(Round_Set.iter().eq(Ours_Set.iter()));

	let mut Ours = Ours;

	assert_eq!(*Ours.entry("c".to_string()).or_insert(4), 4);

	assert_eq!(Ours.remove("a"), Some(1));

	assert_eq!(
		Ours.range("b".to_string()..)
			.map(|(Key, Value)| (Key.clone(), *Value))
			.collect::<Vec<_>>(),

		vec![("b".to_string(), 3), ("c".to_string(), 4)]
	);

	assert_eq!(Ours.pop_first(), Some(("b".to_string(), 3)));

	assert_eq!(Ours.pop_last(), Some(("c".to_string(), 4)));

	assert!(Ours.is_empty());
}

// ---------------------------------------------------------------------------
// Shared verification Outcomes report/CLI surface + full/release bypass
// ---------------------------------------------------------------------------

#[test]
fn cli_accepts_full_release_outcomes_and_jsonl_flags() {

	use clap::Parser;

	use LibraryMaintain::CLI::{Root::CLIRootRow as CLIRoot, Verb::CLIVerbEnumType as Verb};

	let Validate = CLIRoot::try_parse_from([
		"Maintain", "Validate", "--Full", "--Release", "--Outcomes", "--JSONL",
	])
	.expect("Validate full/release/outcomes/jsonl parse");

	match Validate.Verb {
		Some(Verb::Validate { Full, Release, Outcomes, JSONL, .. }) => {
			assert!(Full);

			assert!(Release);

			assert!(Outcomes);

			assert!(JSONL);
		},

		Other => panic!("expected Validate verb, got {Other:?}"),
	}

	let Gate = CLIRoot::try_parse_from([
		"Maintain", "Gate", "--Full", "--Release", "--Outcomes", "--JSON", "--JSONL",
	])
	.expect("Gate full/release/outcomes/json/jsonl parse");

	match Gate.Verb {
		Some(Verb::Gate { Full, Release, Outcomes, JSON, JSONL, .. }) => {
			assert!(Full);

			assert!(Release);

			assert!(Outcomes);

			assert!(JSON);

			assert!(JSONL);
		},

		Other => panic!("expected Gate verb, got {Other:?}"),
	}

	let Regenerate = CLIRoot::try_parse_from([
		"Maintain", "Regenerate", "--Full", "--Release", "--Outcomes", "--JSON", "--JSONL",
	])
	.expect("Regenerate full/release/outcomes/json/jsonl parse");

	match Regenerate.Verb {
		Some(Verb::Regenerate { Full, Release, Outcomes, JSON, JSONL, .. }) => {
			assert!(Full);

			assert!(Release);

			assert!(Outcomes);

			assert!(JSON);

			assert!(JSONL);
		},

		Other => panic!("expected Regenerate verb, got {Other:?}"),
	}
}

#[test]
fn impact_selection_savings_reports_selected_and_total_counts() {

	let Request = Select::Request {
		Affected:vec![String::from(
			"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",
		)],
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root(), &Request).expect("plan");

	let Savings = Plan.Savings_JSON();

	assert_eq!(Savings["mode"], "selected");

	assert_eq!(
		Savings["validators"]["total"].as_u64().unwrap() as usize,

		LibraryMaintain::Registry::Validators().len()
	);

	assert!(
		(Savings["validators"]["selected"].as_u64().unwrap() as usize)
			< LibraryMaintain::Registry::Validators().len()
	);

	assert_eq!(
		Savings["gates"]["total"].as_u64().unwrap() as usize,

		LibraryMaintain::Gate::Checks::All().len()
			+ LibraryMaintain::Registry::Derivation_Gates().len()
	);

	let Full = Select::Build(&Root(), &Select::Request::default())
		.expect("full plan");

	let Full_Savings = Full.Savings_JSON();

	assert_eq!(Full_Savings["mode"], "full");

	assert_eq!(
		Full_Savings["validators"]["selected"],

		Full_Savings["validators"]["total"]
	);

	assert_eq!(
		Full_Savings["gates"]["selected"],

		Full_Savings["gates"]["total"]
	);

	assert_eq!(Full_Savings["rows"]["selected"], Full_Savings["rows"]["total"]);
}

#[test]
fn incremental_outcomes_report_cache_why_and_jsonl_rows() {

	let Fixture = Scratch("outcomes-report");

	Write_Fixture(&Fixture, "Source/Input.txt", "one\n");

	let Identity = Incremental::Identity(
		&Fixture,

		Incremental::Stage_Gate,

		"ReportedCheck",

		CACHE_INPUTS,

		CACHE_CONFIG,
	)
	.expect("identity");

	assert!(Incremental::Record(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"ReportedCheck",
	));

	let Rows = Incremental::Outcomes(&Fixture);

	assert_eq!(Rows.len(), 1);

	let Row = &Rows[0];

	assert_eq!(Row.Stage, Incremental::Stage_Gate);

	assert_eq!(Row.Name, "ReportedCheck");

	assert_eq!(Row.Namespace, Incremental::Namespace_Gate);

	assert_eq!(Row.Cache, Hosted::Stage::Cache_Status::Hit);

	assert_eq!(Row.Why, Hosted::Stage::Why_Rebuilt::Current);

	assert!(Row.Passed);

	let Json = Row.To_JSON();

	for Key in [
		"stage",

		"name",

		"namespace",

		"cache",

		"why",

		"passed",

		"generator",

		"input_digest",

		"configuration_digest",

		"output_digest",
	] {
		assert!(Json.get(Key).is_some(), "missing JSON key {Key}");
	}

	assert_eq!(Json["cache"], "hit");

	assert_eq!(Json["why"], "current");

	let Report = Incremental::Outcomes_JSON(&Fixture);

	assert_eq!(Report["count"], 1);

	assert_eq!(Report["outcomes"][0]["name"], "ReportedCheck");

	let Jsonl = Incremental::Outcomes_JSONL(&Fixture);

	assert_eq!(Jsonl.lines().count(), 1);

	let Parsed:serde_json::Value =
		serde_json::from_str(Jsonl.lines().next().unwrap()).expect("jsonl row");

	assert_eq!(Parsed["stage"], Incremental::Stage_Gate);

	let Savings = Incremental::Cache_Savings(&Fixture);

	assert_eq!(Savings["total"], 1);

	assert_eq!(Savings["hits"], 1);

	assert_eq!(Savings["passed"], 1);

	assert_eq!(Savings["by_stage"][0]["stage"], Incremental::Stage_Gate);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn incremental_run_savings_counts_cache_outcomes_and_prefix() {

	let Record = |Stage:&str,

	              Cache:Hosted::Stage::Cache_Status,

	              Why:Hosted::Stage::Why_Rebuilt,

	              Wall:u64,

	              Success:bool| {
		Hosted::Stage::Record {
			Stage:Stage.to_string(),

			Owner:String::from("Test"),

			Timestamp_Millis:0,

			Wall_Millis:Wall,

			CPU_Millis:None,

			Peak_Memory_Bytes:None,

			Input_Digest:None,

			Output_Digest:None,

			Cache,

			Why_Rebuilt:Why,

			Changed:false,

			Success,
		}
	};

	let Records = vec![
		Record(
			"Maintain.Gate.CheckA",

			Hosted::Stage::Cache_Status::Hit,

			Hosted::Stage::Why_Rebuilt::Current,

			5,

			true,
		),

		Record(
			"Maintain.Gate.CheckB",

			Hosted::Stage::Cache_Status::Miss,

			Hosted::Stage::Why_Rebuilt::Cold,

			20,

			true,
		),

		Record(
			"Maintain.Gate.CheckC",

			Hosted::Stage::Cache_Status::Uncached,

			Hosted::Stage::Why_Rebuilt::Always_Run,

			7,

			false,
		),

		Record(
			"Maintain.Validate.Other",

			Hosted::Stage::Cache_Status::Hit,

			Hosted::Stage::Why_Rebuilt::Current,

			100,

			true,
		),
	];

	let Savings = Incremental::Run_Savings(&Records, "Maintain.Gate");

	assert_eq!(Savings["runs"], 3);

	assert_eq!(Savings["hits"], 1);

	assert_eq!(Savings["misses"], 1);

	assert_eq!(Savings["uncached"], 1);

	assert_eq!(Savings["failed"], 1);

	assert_eq!(Savings["hit_wall_millis"], 5);

	assert_eq!(Savings["rebuild_wall_millis"], 27);
}

#[test]
fn incremental_bypass_scope_forces_cache_disabled_misses_and_skips_records() {

	assert!(!Incremental::Bypass_Active());

	let Fixture = Scratch("bypass-scope");

	Write_Fixture(&Fixture, "Source/Input.txt", "one\n");

	let Identity = Incremental::Identity(
		&Fixture,

		Incremental::Stage_Gate,

		"BypassCheck",

		CACHE_INPUTS,

		CACHE_CONFIG,
	)
	.expect("identity");

	assert!(Incremental::Record(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"BypassCheck",
	));

	assert!(Incremental::Probe(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"BypassCheck",
	)
	.Is_Hit());

	{
		let _Outer = Incremental::Bypass_Scope::Enter();

		assert!(Incremental::Bypass_Active());

		let Miss = Incremental::Probe(
			&Fixture,

			&Identity,

			Incremental::Stage_Gate,

			"BypassCheck",
		);

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Cache(), Hosted::Stage::Cache_Status::Uncached);

		assert_eq!(Miss.Why(), Hosted::Stage::Why_Rebuilt::Cache_Disabled);

		assert!(!Incremental::Record(
			&Fixture,

			&Identity,

			Incremental::Stage_Gate,

			"BypassCheck",
		));

		{
			let _Inner = Incremental::Bypass_Scope::Enter();

			assert!(Incremental::Bypass_Active());
		}

		assert!(Incremental::Bypass_Active());
	}

	assert!(!Incremental::Bypass_Active());

	assert!(Incremental::Probe(
		&Fixture,

		&Identity,

		Incremental::Stage_Gate,

		"BypassCheck",
	)
	.Is_Hit());

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn validate_options_default_keeps_cache_enabled_and_full_sets_no_cache() {

	assert!(!Options::ValidateModelOptionsRow::default().No_Cache);

	let Bag = Options::ValidateModelOptionsRow {
		No_Cache:true,
		..Options::ValidateModelOptionsRow::default()
	};

	assert!(Bag.No_Cache);
}

#[test]
fn impact_closure_json_is_ready_for_validate_and_gate_report_extras() {

	let Request = Select::Request {
		Affected:vec![String::from(
			"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",
		)],
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root(), &Request).expect("plan");

	let Closure = LibraryMaintain::Validate::Impact::Closure_From_Plan(&Root(), &Plan)
		.expect("impact closure from plan");

	assert_eq!(Closure["schema"], "Land.ImpactClosure/1");

	assert!(Closure["fact_families"].is_array(), "{Closure}");

	assert!(Closure["reasons"].is_array(), "{Closure}");

	let Full = LibraryMaintain::Validate::Impact::Closure_JSON(
		&Root(),

		&Select::Request::default(),
	)
	.expect("full impact closure");

	assert_eq!(Full["schema"], "Land.ImpactClosure/1");

	assert!(Full["fact_families"].is_array(), "{Full}");

	assert!(Full["reasons"].is_array(), "{Full}");
}

#[test]
fn impact_plan_json_and_closure_lines_expose_closure_without_changing_selection() {

	let Root = Root();

	let Changed = vec![String::from(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
	)];

	let Request = Select::Request {
		Affected:Changed.clone(),
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root, &Request).expect("plan");

	let Equivalent =
		Select::Build_With_Changed(&Root, &Request, Vec::new()).expect("equivalent plan");

	assert_eq!(Plan, Equivalent);

	let JSON =
		LibraryMaintain::Validate::Impact::Plan_JSON(&Root, &Plan).expect("plan json");

	assert_eq!(JSON["schema"], "Land.ImpactSelection/1");

	assert_eq!(JSON["impact"]["schema"], "Land.ImpactClosure/1");

	assert!(JSON["impact"]["fact_families"].is_array());

	assert!(JSON["impact"]["cross_shard"].is_array());

	assert!(JSON["impact"]["cross_owner"].is_array());

	assert!(JSON["impact"]["reasons"].is_array());

	let Selection = Plan.To_JSON();

	let mut Stripped = JSON.clone();

	if let Some(Object) = Stripped.as_object_mut() {
		Object.remove("impact");
	}

	assert_eq!(Stripped, Selection);

	let Again =
		LibraryMaintain::Validate::Impact::Plan_JSON(&Root, &Plan).expect("plan json again");

	assert_eq!(JSON, Again);

	let Closure = LibraryMaintain::Validate::Impact::Query_Plan(&Root, &Plan)
		.expect("query plan")
		.Closure();

	let Lines = Closure.Lines(false);

	assert!(Lines.iter().any(|Each| Each.contains("IMPACT  fact-family")));

	assert!(Lines.iter().any(|Each| Each.contains("IMPACT  cross-shard")));

	assert!(Lines.iter().any(|Each| Each.contains("IMPACT  reason")));

	assert_eq!(Lines, Closure.Lines(false));

	let Quiet = Closure.Lines(true);

	assert_eq!(Quiet.len(), 1);

	assert!(Quiet[0].starts_with("IMPACT  mode="));
}

#[test]
fn impact_closure_counts_project_into_performance_selection_and_budgets() {

	let Root = Root();

	let Changed = vec![String::from(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
	)];

	let Request = Select::Request {
		Affected:Changed.clone(),
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root, &Request).expect("plan");

	let Closure = LibraryMaintain::Validate::Impact::Query_Plan(&Root, &Plan)
		.expect("query plan")
		.Closure();

	let Selection = LibraryMaintain::Performance::Metrics::Selection::From_Plan(&Plan)
		.With_Closure(&Closure);

	let Impact = Selection.Impact.as_ref().expect("impact counts");

	assert_eq!(Impact.Mode, Closure.Mode.Label());

	assert_eq!(Impact.Full_Fallback, Closure.Full_Fallback);

	assert_eq!(Impact.Owners.Value(), Closure.Owners.len() as u64);

	assert_eq!(Impact.Fact_Families.Value(), Closure.Fact_Families.len() as u64);

	assert_eq!(Impact.Producers.Value(), Closure.Producers.len() as u64);

	assert_eq!(Impact.Artifacts.Value(), Closure.Artifacts.len() as u64);

	assert_eq!(Impact.Stages.Value(), Closure.Stages.len() as u64);

	assert_eq!(Impact.Shards.Value(), Closure.Shards.len() as u64);

	assert_eq!(Impact.Cross_Owner.Value(), Closure.Cross_Owner.len() as u64);

	assert_eq!(Impact.Cross_Shard.Value(), Closure.Cross_Shard.len() as u64);

	assert_eq!(Impact.Reasons.Value(), Closure.Reasons.len() as u64);

	let Report = LibraryMaintain::Performance::Metrics::Build(
		&LibraryMaintain::Performance::Metrics::Sample {
			Selection:Some(Selection.clone()),
			..Default::default()
		},
	);

	let Row = Report.Selection.as_ref().expect("selection row");

	assert_eq!(
		Row.Selection.Impact.as_ref().expect("impact row").Producers.Value(),

		Closure.Producers.len() as u64
	);

	let JSON = LibraryMaintain::Performance::Metrics::Render_JSON(&Report);

	assert!(JSON.contains("\"Impact\""));

	let JSONL = LibraryMaintain::Performance::Metrics::Render_JSONL(&Report);

	assert!(JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"selection\"") && Each.contains("\"Impact\"")
	}));

	for (ID, Expected) in [
		("selection.impact-total", Impact.Total.Value()),

		("selection.impact-owners", Closure.Owners.len()),

		("selection.impact-fact-families", Closure.Fact_Families.len()),

		("selection.impact-producers", Closure.Producers.len()),

		("selection.impact-artifacts", Closure.Artifacts.len()),

		("selection.impact-stages", Closure.Stages.len()),

		("selection.impact-shards", Closure.Shards.len()),

		("selection.impact-cross-owner", Closure.Cross_Owner.len()),

		("selection.impact-cross-shard", Closure.Cross_Shard.len()),
	] {
		assert_eq!(
			LibraryMaintain::Performance::Metrics::Budget::Value(&Report, ID),

			Some(Expected as u64),

			"{ID}"
		);
	}

	assert!(LibraryMaintain::Performance::Metrics::Budget::Rows()
		.iter()
		.any(|Each| Each.ID == "selection.impact-producers"));

	assert!(LibraryMaintain::Performance::Metrics::Budget::Validate().is_empty());

	let Without = LibraryMaintain::Performance::Metrics::Build(
		&LibraryMaintain::Performance::Metrics::Sample {
			Selection:Some(
				LibraryMaintain::Performance::Metrics::Selection::From_Plan(&Plan),
			),
			..Default::default()
		},
	);

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value(
			&Without,

			"selection.impact-producers"
		),

		None
	);

	assert!(LibraryMaintain::Performance::Metrics::Budget::Value(
		&Without,

		"selection.selected-total"
	)
	.is_some());

	assert!(!LibraryMaintain::Performance::Metrics::Render_JSON(&Without)
		.contains("\"Impact\""));
}

#[test]
fn impact_closure_flows_into_validate_savings_json_and_summary() {

	let Root = Root();

	let Changed = vec![String::from(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
	)];

	let Request = Select::Request {
		Affected:Changed.clone(),
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root, &Request).expect("plan");

	let Closure = LibraryMaintain::Validate::Impact::Query_Plan(&Root, &Plan)
		.expect("query plan")
		.Closure();

	let Savings = LibraryMaintain::Validate::Incremental::Savings_JSON(
		&Root,

		Some(&Plan),

		&[],

		"Maintain.Validate",
	);

	assert!(Savings.get("cache").is_some());

	assert!(Savings.get("run").is_some());

	assert!(Savings.get("selection").is_some());

	let Impact = &Savings["impact"];

	assert_eq!(Impact["Owners"], serde_json::json!(Closure.Owners.len()));

	assert_eq!(
		Impact["Fact_Families"],

		serde_json::json!(Closure.Fact_Families.len())
	);

	assert_eq!(Impact["Producers"], serde_json::json!(Closure.Producers.len()));

	assert_eq!(Impact["Artifacts"], serde_json::json!(Closure.Artifacts.len()));

	assert_eq!(Impact["Stages"], serde_json::json!(Closure.Stages.len()));

	assert_eq!(Impact["Shards"], serde_json::json!(Closure.Shards.len()));

	assert_eq!(
		Impact["Cross_Owner"],

		serde_json::json!(Closure.Cross_Owner.len())
	);

	assert_eq!(
		Impact["Cross_Shard"],

		serde_json::json!(Closure.Cross_Shard.len())
	);

	let Total = Closure.Owners.len()

		+ Closure.Fact_Families.len()

		+ Closure.Producers.len()

		+ Closure.Artifacts.len()

		+ Closure.Stages.len()

		+ Closure.Shards.len()

		+ Closure.Cross_Owner.len()

		+ Closure.Cross_Shard.len();

	assert_eq!(Impact["Total"], serde_json::json!(Total));

	let Again = LibraryMaintain::Validate::Incremental::Savings_JSON(
		&Root,

		Some(&Plan),

		&[],

		"Maintain.Validate",
	);

	assert_eq!(Savings, Again);

	let Text = LibraryMaintain::Validate::Incremental::Savings_Summary(
		&Root,

		Some(&Plan),

		&[],

		"Maintain.Validate",
	);

	assert!(Text.contains("impact_total="), "{Text}");

	assert!(Text.contains("impact_producers="), "{Text}");

	assert_eq!(
		Text,

		LibraryMaintain::Validate::Incremental::Savings_Summary(
			&Root,

			Some(&Plan),

			&[],

			"Maintain.Validate"
		)
	);

	let Full = LibraryMaintain::Validate::Incremental::Savings_JSON(
		&Root,

		None,

		&[],

		"Maintain.Validate",
	);

	assert!(Full["selection"].is_null());

	assert!(Full["impact"].is_object(), "{Full}");

	let Full_Text = LibraryMaintain::Validate::Incremental::Savings_Summary(
		&Root,

		None,

		&[],

		"Maintain.Validate",
	);

	assert!(Full_Text.starts_with("selection=full "), "{Full_Text}");

	assert!(Full_Text.contains("impact_total="), "{Full_Text}");

	let Selection = Plan.Savings_JSON();

	assert!(Selection.get("validators").is_some());
}

#[test]
fn impact_selection_helpers_project_request_plan_and_full_closure() {

	let Root = Root();

	let Changed = vec![String::from(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
	)];

	let Request = Select::Request {
		Affected:Changed.clone(),
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root, &Request).expect("plan");

	let Closure = LibraryMaintain::Validate::Impact::Query_Plan(&Root, &Plan)
		.expect("query plan")
		.Closure();

	let Plain =
		LibraryMaintain::Performance::Metrics::Selection::From_Plan(&Plan);

	let For_Plan = LibraryMaintain::Performance::Metrics::Selection::For_Plan(
		&Root,

		&Plan,
	);

	assert_eq!(For_Plan.Mode, Plain.Mode);

	assert_eq!(For_Plan.Selected_Total, Plain.Selected_Total);

	assert_eq!(
		For_Plan.Impact.as_ref().expect("impact counts").Producers,

		Closure.Producers.len()
	);

	assert_eq!(
		For_Plan,

		LibraryMaintain::Performance::Metrics::Selection::For_Plan(&Root, &Plan)
	);

	let For_Request =
		LibraryMaintain::Performance::Metrics::Selection::For_Request(
			&Root,

			&Request,
		)
		.expect("request selection");

	assert_eq!(For_Request, For_Plan);

	let Full =
		LibraryMaintain::Performance::Metrics::Selection::Full_With_Impact(&Root)
			.expect("full selection");

	assert_eq!(Full.Mode, "full");

	assert!(Full.Impact.is_some());

	assert_eq!(
		Full,

		LibraryMaintain::Performance::Metrics::Selection::Full_With_Impact(&Root)
			.expect("full selection again")
	);

	let Full_Closure =
		LibraryMaintain::Validate::Impact::Query_Request(
			&Root,

			&Select::Request::default(),
		)
		.expect("full query")
		.Closure();

	assert_eq!(
		Full.Impact.as_ref().expect("full impact").Total,

		LibraryMaintain::Performance::Metrics::Impact_Selection::From_Closure(
			&Full_Closure
		)
		.Total
	);

	let Report = LibraryMaintain::Performance::Metrics::Build(
		&LibraryMaintain::Performance::Metrics::Sample {
			Selection:Some(Full.clone()),
			..Default::default()
		},
	);

	let Row = Report.Selection.as_ref().expect("selection row");

	assert_eq!(Row.Selection.Impact, Full.Impact);
}

#[test]
fn impact_and_prune_budget_json_jsonl_are_deterministic_and_trace_only_incomparable() {

	let Root = Root();

	let Changed = vec![String::from(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",
	)];

	let Request = Select::Request {
		Affected:Changed,
		..Select::Request::default()
	};

	let Plan = Select::Build(&Root, &Request).expect("plan");

	let Closure = LibraryMaintain::Validate::Impact::Query_Plan(&Root, &Plan)
		.expect("query plan")
		.Closure();

	let Selection = LibraryMaintain::Performance::Metrics::Selection::For_Plan(
		&Root,

		&Plan,
	);

	let Prune = LibraryMaintain::Validate::Incremental::Prune_Report {
		Scanned:5,

		Kept:3,

		Pruned:2,

		Corrupt:1,

		Failed:0,

		Reclaimed_Bytes:1024,

		Invalidated:1,
		..Default::default()
	};

	let Report = LibraryMaintain::Performance::Metrics::Build(
		&LibraryMaintain::Performance::Metrics::Sample {
			Selection:Some(Selection.clone()),
			Verification_Prune:Some(Prune.clone()),
			..Default::default()
		},
	);

	let JSON = LibraryMaintain::Performance::Metrics::Render_JSON(&Report);

	assert_eq!(
		JSON,

		LibraryMaintain::Performance::Metrics::Render_JSON(&Report)
	);

	assert!(JSON.contains("\"Impact\""), "{JSON}");

	assert!(JSON.contains("\"Verification_Prune\""), "{JSON}");

	let JSONL = LibraryMaintain::Performance::Metrics::Render_JSONL(&Report);

	assert_eq!(
		JSONL,

		LibraryMaintain::Performance::Metrics::Render_JSONL(&Report)
	);

	assert!(JSONL.lines().any(|Each| {
		Each.contains("\"kind\":\"selection\"") && Each.contains("\"Impact\"")
	}));

	assert!(JSONL
		.lines()
		.any(|Each| Each.contains("\"kind\":\"verification-prune\"")));

	for ID in [
		"selection.impact-producers",

		"verification.prune-pruned",

		"verification.invalidated",
	] {
		assert!(
			LibraryMaintain::Performance::Metrics::Budget::Rows()
				.iter()
				.any(|Each| Each.ID == ID),

			"{ID}"
		);
	}

	for (ID, Expected) in [
		("selection.impact-producers", Closure.Producers.len() as u64),

		("verification.prune-pruned", 2),

		("verification.prune-corrupt", 1),

		("verification.prune-reclaimed-bytes", 1024),

		("verification.invalidated", 1),
	] {
		assert_eq!(
			LibraryMaintain::Performance::Metrics::Budget::Value(&Report, ID),

			Some(Expected),

			"{ID}"
		);
	}

	let Measured = LibraryMaintain::Performance::Metrics::Budget::Measure(&Report);

	assert!(Measured.get("selection.impact-producers").is_some());

	assert!(Measured.get("verification.prune-pruned").is_some());

	assert!(Measured.get("verification.invalidated").is_some());

	assert!(LibraryMaintain::Performance::Metrics::Budget::Check(
		&Report,

		&Report
	)
	.is_ok());

	let First = LibraryMaintain::Performance::Metrics::Budget::Evaluate(
		&Report,

		&Report,
	);

	let Second = LibraryMaintain::Performance::Metrics::Budget::Evaluate(
		&Report,

		&Report,
	);

	assert_eq!(First.len(), Second.len());

	for (Each, Again) in First.iter().zip(Second.iter()) {
		assert_eq!(Each.ID, Again.ID);

		assert_eq!(Each.Baseline, Again.Baseline);

		assert_eq!(Each.Measured, Again.Measured);
	}

	for ID in [
		"selection.impact-producers",

		"verification.prune-pruned",

		"verification.invalidated",
	] {
		let Row = First
			.iter()
			.find(|Each| Each.ID == ID)
			.unwrap_or_else(|| panic!("budget row {ID} missing"));

		assert!(Row.Baseline.is_some(), "{ID}");

		assert!(Row.Measured.is_some(), "{ID}");

		assert!(Row.Evaluation.is_some(), "{ID}");
	}

	let Trace = LibraryMaintain::Performance::Metrics::Build(
		&LibraryMaintain::Performance::Metrics::Sample::default(),
	);

	for ID in [
		"selection.impact-producers",

		"verification.prune-pruned",

		"verification.invalidated",
	] {
		assert_eq!(
			LibraryMaintain::Performance::Metrics::Budget::Value(&Trace, ID),

			None,

			"{ID}"
		);
	}

	let Trace_Measured = LibraryMaintain::Performance::Metrics::Budget::Measure(&Trace);

	assert!(Trace_Measured.get("selection.impact-producers").is_none());

	assert!(Trace_Measured.get("verification.prune-pruned").is_none());

	assert!(Trace_Measured.get("verification.invalidated").is_none());

	assert!(LibraryMaintain::Performance::Metrics::Budget::Check(
		&Trace,

		&Trace
	)
	.is_ok());

	let Trace_Results = LibraryMaintain::Performance::Metrics::Budget::Evaluate(
		&Trace,

		&Trace,
	);

	for ID in [
		"selection.impact-producers",

		"verification.prune-pruned",

		"verification.invalidated",
	] {
		let Row = Trace_Results
			.iter()
			.find(|Each| Each.ID == ID)
			.unwrap_or_else(|| panic!("budget row {ID} missing"));

		assert_eq!(Row.Baseline, None, "{ID}");

		assert_eq!(Row.Measured, None, "{ID}");

		assert!(Row.Evaluation.is_none(), "{ID}");
	}

	let Trace_JSON = LibraryMaintain::Performance::Metrics::Render_JSON(&Trace);

	assert!(!Trace_JSON.contains("\"Impact\""), "{Trace_JSON}");

	let Trace_Value:serde_json::Value =
		serde_json::from_str(&Trace_JSON).expect("trace json");

	assert!(Trace_Value["Selection"].is_null(), "{Trace_JSON}");

	assert!(Trace_Value["Verification_Prune"].is_null(), "{Trace_JSON}");

	let Trace_JSONL = LibraryMaintain::Performance::Metrics::Render_JSONL(&Trace);

	assert!(!Trace_JSONL.contains("\"kind\":\"selection\""));

	assert!(!Trace_JSONL.contains("\"kind\":\"verification-prune\""));

	let Without = LibraryMaintain::Performance::Metrics::Build(
		&LibraryMaintain::Performance::Metrics::Sample {
			Selection:Some(
				LibraryMaintain::Performance::Metrics::Selection::From_Plan(&Plan),
			),
			..Default::default()
		},
	);

	assert!(LibraryMaintain::Performance::Metrics::Budget::Value(
		&Without,

		"selection.selected-total"
	)
	.is_some());

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value(
			&Without,

			"selection.impact-producers"
		),

		None
	);

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value(
			&Without,

			"verification.prune-pruned"
		),

		None
	);
}

#[test]
fn pipeline_emit_projects_prune_and_impact_into_metrics_budgets() {

	let _Serial = TestSupport::Serial::Fn();

	let Fixture = Scratch("pipeline-emit-budget");

	let _Cache = TestSupport::Environment::Cache::Fn(&Fixture, true);

	let Prune = LibraryMaintain::Validate::Incremental::Prune_Report {
		Scanned:5,

		Kept:3,

		Pruned:2,

		Corrupt:1,

		Failed:0,

		Reclaimed_Bytes:1024,

		Invalidated:1,

		..Default::default()
	};

	let mut Closure = LibraryMaintain::Validate::Impact::Closure::Empty(
		LibraryMaintain::Validate::Select::Mode::Full,
	);

	Closure.Owners.push(String::from("Maintain"));

	Closure.Fact_Families.push(String::from("Service"));

	Closure.Producers.push(String::from("Maintain.Codegen"));

	Closure.Stages.push(String::from("gate"));

	let Pipeline = LibraryMaintain::Build::Pipeline::Report {
		Selection:Some(LibraryMaintain::Build::Pipeline::Selection::Regenerate),

		Stages:Vec::new(),

		Passed:true,

		Bypass:false,

		Verification_Prune:Some(Prune.clone()),

		Impact:Some(Closure.clone()),

		Shard_Provenance:None,

		Certificate_Outcomes:None,
	};

	let Emitted = LibraryMaintain::Performance::Metrics::Emit_Pipeline(
		&Fixture,

		&Pipeline,
	)
	.expect("emit pipeline metrics");

	assert_eq!(Emitted.Verification_Prune.as_ref(), Some(&Prune));

	let Row = Emitted.Pipeline.as_ref().expect("pipeline row");

	assert_eq!(Row.Verification_Prune.as_ref(), Some(&Prune));

	assert_eq!(
		Row.Impact.as_ref().map(|Each| Each.Producers),

		Some(Closure.Producers.len())
	);

	let Stored = LibraryMaintain::Performance::Metrics::Read_Report(&Fixture)
		.expect("read metrics")
		.expect("stored metrics");

	assert_eq!(Stored.Verification_Prune.as_ref(), Some(&Prune));

	for (ID, Expected) in [
		("verification.prune-pruned", 2u64),

		("verification.prune-corrupt", 1),

		("verification.prune-reclaimed-bytes", 1024),

		("verification.invalidated", 1),
	] {
		assert_eq!(
			LibraryMaintain::Performance::Metrics::Budget::Value(&Stored, ID),

			Some(Expected),

			"{ID}"
		);
	}

	let Measured = LibraryMaintain::Performance::Metrics::Budget::Measure(&Stored);

	assert!(Measured.get("verification.prune-pruned").is_some());

	assert!(Measured.get("verification.invalidated").is_some());

	assert!(LibraryMaintain::Performance::Metrics::Budget::Check(
		&Stored,

		&Stored
	)
	.is_ok());

	let Bypass = LibraryMaintain::Build::Pipeline::Report {
		Selection:Some(LibraryMaintain::Build::Pipeline::Selection::Regenerate),

		Stages:Vec::new(),

		Passed:true,

		Bypass:true,

		Verification_Prune:None,

		Impact:Some(Closure),

		Shard_Provenance:None,

		Certificate_Outcomes:None,
	};

	let Bypass_Emitted = LibraryMaintain::Performance::Metrics::Emit_Pipeline(
		&Fixture,

		&Bypass,
	)
	.expect("emit bypass pipeline metrics");

	assert!(Bypass_Emitted.Verification_Prune.is_none());

	assert!(Bypass_Emitted
		.Pipeline
		.as_ref()
		.expect("bypass pipeline row")
		.Verification_Prune
		.is_none());

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value(
			&Bypass_Emitted,

			"verification.prune-pruned"
		),

		None
	);

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value(
			&Bypass_Emitted,

			"verification.invalidated"
		),

		None
	);

	let Bypass_Json:serde_json::Value = serde_json::from_str(
		&LibraryMaintain::Performance::Metrics::Render_JSON(&Bypass_Emitted),
	)
	.expect("bypass metrics json");

	assert!(Bypass_Json["Verification_Prune"].is_null());

	let _ = std::fs::remove_dir_all(&Fixture);
}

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

#[test]
fn whole_file_read_guard_flags_hash_compare_reads_and_accepts_streaming_owners() {

	use Check::Whole_File_Read::{Allowed, Run};

	let Dirty = Scratch("whole-file-read-dirty");

	let Paths:Vec<&str> = Allowed.iter().map(|(Path, _)| *Path).collect();

	let mut Unique = Paths.clone();

	Unique.sort();

	Unique.dedup();

	assert_eq!(Unique.len(), Paths.len(), "allowlist paths are unique");

	assert!(
		Paths.windows(2).all(|Pair| Pair[0] < Pair[1]),

		"allowlist paths are sorted"
	);

	let Root = Root();

	for (Path, Reason) in Allowed {
		let Allowed_Text = std::fs::read_to_string(Root.join(*Path)).unwrap_or_default();

		assert!(
			Allowed_Text.contains("std::fs::read")
				|| Allowed_Text.contains("read_to_string")
				|| Allowed_Text.contains("read_to_end")
				|| Allowed_Text.contains("fs::read("),

			"{Path} is allowlisted but no whole-file read pattern remains"
		);

		assert!(
			Path.starts_with("Element/") || Path.starts_with("Substrate/"),

			"{Path}"
		);

		assert!(Path.ends_with(".rs"), "{Path}");

		assert!(!Path.contains('\\'), "{Path}");

		assert!(!Path.starts_with('/') && !Path.contains("//"), "{Path}");

		assert!(
			!Path.ends_with("/Tests.rs")
				&& !Path.ends_with("/tests.rs")
				&& !Path.ends_with("_Test.rs"),

			"{Path}"
		);

		for Segment in Path.split('/') {
			assert!(
				!matches!(
					Segment,

					"node_modules"
						| "Target"
						| "target"
						| ".git"
						| "dist"
						| "Generated"
						| "Documentation"
						| "coverage"
						| "Tests"
						| "tests"
				),

				"{Path} must not allowlist an unscanned directory"
			);
		}

		assert!(!Reason.is_empty(), "{Path} documents a reason");

		assert_eq!(
			Reason.trim(),

			*Reason,
			"{Path} reason has surrounding whitespace"
		);

		assert!(!Reason.contains('\n'), "{Path} reason is one line");
	}

	Write_Fixture(
		&Dirty,

		"Substrate/Hosted/Source/Sample.rs",

		"fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n\nfn Compare_It(Path:&Path, Text:&str) -> bool {\n\tlet Ok(Existing) = std::fs::read_to_string(Path) else {\n\t\treturn false;\n\t};\n\n\tExisting == Text\n}\n\nfn Copy_It(From:&Path, To:&Path) {\n\tlet Bytes = std::fs::read(From).expect(\"read\");\n\n\tlet _ = Hosted::File::WriteChangedBytes::Fn(To, &Bytes);\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Substrate/Store/Source/Tests.rs",

		"fn Unit(Path:&Path) {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tlet _ = Hosted::Digest::Bytes::Fn(&Bytes);\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Cargo.toml",

		"[workspace]\nmembers = []\nexclude = [\"Element/Water\", \"Element/Maintain/Excluded\", \"Element/Maintain/Partial/Source\", \"Element/Maintain/Trailing/\"]\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/CodegenContract/Source/Sample.rs",

		"fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Substrate/Spatial/Source/Sample.rs",

		"fn Compare_It(Path:&Path, Text:&str) -> bool {\n\tlet Ok(Existing) = std::fs::read_to_string(Path) else {\n\t\treturn false;\n\t};\n\n\tExisting == Text\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Mountain/Composition/Configuration/Source/Sample.rs",

		"fn Copy_It(From:&Path, To:&Path) {\n\tlet Bytes = std::fs::read(From).expect(\"read\");\n\n\tlet _ = Hosted::File::WriteChangedBytes::Fn(To, &Bytes);\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Water/Source/Sample.rs",

		"fn Excluded(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Air/Configuration/Source/Sample.rs",

		"async fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = tokio::fs::read(Path).await.expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Substrate/Store/Source/Tests/Helper.rs",

		"fn Unit(Path:&Path) {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tlet _ = Hosted::Digest::Bytes::Fn(&Bytes);\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Dependency/Source/Sample.rs",

		"fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/ServiceGraph/Source/Sample.rs",

		"fn Compare_It(Path:&Path, Text:&str) -> bool {\n\tlet Ok(Existing) = std::fs::read_to_string(Path) else {\n\t\treturn false;\n\t};\n\n\tExisting == Text\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/ValidateModel/Source/Sample.rs",

		"fn Copy_It(From:&Path, To:&Path) {\n\tlet Bytes = std::fs::read(From).expect(\"read\");\n\n\tlet _ = Hosted::File::WriteChangedBytes::Fn(To, &Bytes);\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Dependency/ServiceGraph/ValidateModel/Source/Sample.rs",

		"fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Dependency/ServiceGraph/ValidateModel/Deep/Leaf/Source/Sample.rs",

		"fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Dual/Source/Sample.rs",

		"fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Dual/Configuration/Source/Sample.rs",

		"fn Compare_It(Path:&Path, Text:&str) -> bool {\n\tlet Ok(Existing) = std::fs::read_to_string(Path) else {\n\t\treturn false;\n\t};\n\n\tExisting == Text\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Excluded/Source/Sample.rs",

		"fn Excluded(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Generated/Source/Sample.rs",

		"fn Ignored(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Test/Source/Sample.rs",

		"fn Ignored(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Dependency/Source/Sample_Test.rs",

		"fn Unit(Path:&Path) {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tlet _ = Hosted::Digest::Bytes::Fn(&Bytes);\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Substrate/Spatial/Source/tests.rs",

		"fn Unit(Path:&Path) {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tlet _ = Hosted::Digest::Bytes::Fn(&Bytes);\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Echo/Source/Sample.rs",

		"fn Digest_It(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Partial/Source/Sample.rs",

		"fn Excluded(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Partial/Configuration/Source/Sample.rs",

		"fn Compare_It(Path:&Path, Text:&str) -> bool {\n\tlet Ok(Existing) = std::fs::read_to_string(Path) else {\n\t\treturn false;\n\t};\n\n\tExisting == Text\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Target/Source/Sample.rs",

		"fn Ignored(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Dual/Source/Scan.rs",

		"fn Scan_It(Path:&Path) -> usize {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tBytes.windows(2).count()\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Trailing/Source/Sample.rs",

		"fn Excluded(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Excluded/Configuration/Source/Sample.rs",

		"fn Excluded(Path:&Path, Text:&str) -> bool {\n\tlet Ok(Existing) = std::fs::read_to_string(Path) else {\n\t\treturn false;\n\t};\n\n\tExisting == Text\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Tests/Source/Sample.rs",

		"fn Ignored(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	Write_Fixture(
		&Dirty,

		"Element/Maintain/Documentation/Source/Sample.rs",

		"fn Ignored(Path:&Path) -> String {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tHosted::Digest::Bytes::Fn(&Bytes)\n}\n",
	);

	let Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Dirty.clone()),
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
			Each.contains("no-whole-file-hash-compare-reads")

				&& Each.contains("Substrate/Hosted/Source/Sample.rs")
		}),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("hash/scan")),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("compare:Existing")),

		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| Each.contains("copy:Bytes")),

		"{Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Tests.rs")),

		"unit-test files are outside the guard: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Substrate/Store/Source/Tests/Helper.rs")),

		"unit-test directories are outside the guard: {Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Air/Configuration/Source/Sample.rs")

				&& Each.contains("hash/scan")
		}),

		"tokio whole-file reads are scanned: {Errors:?}"
	);

	for Expected in [
		"Element/Maintain/CodegenContract/Source/Sample.rs",

		"Element/Maintain/Dependency/Source/Sample.rs",

		"Element/Maintain/ServiceGraph/Source/Sample.rs",

		"Element/Maintain/ValidateModel/Source/Sample.rs",

		"Element/Maintain/Dependency/ServiceGraph/ValidateModel/Source/Sample.rs",

		"Element/Maintain/Dependency/ServiceGraph/ValidateModel/Deep/Leaf/Source/Sample.rs",

		"Element/Maintain/Dual/Source/Sample.rs",

		"Element/Maintain/Dual/Configuration/Source/Sample.rs",

		"Element/Echo/Source/Sample.rs",

		"Element/Maintain/Partial/Configuration/Source/Sample.rs",

		"Substrate/Spatial/Source/Sample.rs",

		"Element/Mountain/Composition/Configuration/Source/Sample.rs",
	] {
		assert!(
			Errors.iter().any(|Each| Each.contains(Expected)),

			"newly governed Source root {Expected} is scanned: {Errors:?}"
		);
	}

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Water/Source/Sample.rs")),

		"workspace-excluded crates are outside the guard: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Excluded/Source/Sample.rs")),

		"nested workspace-excluded crates are outside the guard: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Excluded/Configuration/Source/Sample.rs")),

		"excluded parent Configuration/Source roots are outside the guard: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Trailing/Source/Sample.rs")),

		"trailing-slash workspace excludes are normalized: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Partial/Source/Sample.rs")),

		"workspace-excluded candidate Source roots are outside the guard: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Target/Source/Sample.rs")),

		"Target directories are outside root discovery: {Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Maintain/Dual/Source/Scan.rs")

				&& Each.contains("hash/scan")
		}),

		"token-scan whole-file reads are flagged: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Generated/Source/Sample.rs")),

		"generated directories are outside the guard: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Test/Source/Sample.rs")),

		"Test trees are outside root discovery: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Tests/Source/Sample.rs")),

		"Tests trees are outside root discovery: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Documentation/Source/Sample.rs")),

		"Documentation directories are outside root discovery: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Element/Maintain/Dependency/Source/Sample_Test.rs")),

		"_Test.rs files are outside the guard: {Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| Each.contains("Substrate/Spatial/Source/tests.rs")),

		"tests.rs files are outside the guard: {Errors:?}"
	);

	let Clean = Scratch("whole-file-read-clean");

	Write_Fixture(
		&Clean,

		"Substrate/Hosted/Source/Clean.rs",

		"fn Stream_It(Path:&Path) -> String {\n\tlet (SHA256, _) = Hosted::Digest::Stream::Read(Path).expect(\"read\");\n\n\tSHA256\n}\n\nfn Compare_It(Path:&Path, Text:&str) -> bool {\n\tHosted::File::Same::Fn(Path, Text.as_bytes())\n}\n\nfn Copy_It(From:&Path, To:&Path) {\n\tlet _ = Hosted::File::CopyChanged::Fn(From, To);\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Substrate/Hosted/Source/Cache/Object.rs",

		"fn Read_It(At:&Path) -> Option<String> {\n\tlet Bytes = std::fs::read(At).ok()?;\n\n\tSome(Hosted::Digest::Bytes::Fn(&Bytes))\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/CodegenContract/Source/Clean.rs",

		"fn Stream_It(Path:&Path) -> String {\n\tlet (SHA256, _) = Hosted::Digest::Stream::Read(Path).expect(\"read\");\n\n\tSHA256\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Substrate/Spatial/Source/Clean.rs",

		"fn Compare_It(Path:&Path, Text:&str) -> bool {\n\tHosted::File::Same::Fn(Path, Text.as_bytes())\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Mountain/Composition/Configuration/Source/Clean.rs",

		"fn Copy_It(From:&Path, To:&Path) {\n\tlet _ = Hosted::File::CopyChanged::Fn(From, To);\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/Format/Source/Rule/Markdown.rs",

		"fn Allowlisted(Path:&Path, Expected:&[u8]) -> bool {\n\tlet Bytes = std::fs::read(Path).expect(\"read\");\n\n\tBytes == Expected\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Substrate/Store/Source/Decoder.rs",

		"fn Decode(Decoder:&mut impl std::io::Read) -> Vec<u8> {\n\tlet mut Buffer = Vec::new();\n\n\tDecoder.read_to_end(&mut Buffer).expect(\"read\");\n\n\tBuffer\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Common/Configuration/Source/Clean.rs",

		"fn Stream_It(Path:&Path) -> String {\n\tlet (SHA256, _) = Hosted::Digest::Stream::Read(Path).expect(\"read\");\n\n\tSHA256\n}\n",
	);

	Write_Fixture(
		&Clean,

		"Element/Maintain/ValidateModel/Source/Clean.rs",

		"fn Stream_It(Path:&Path) -> String {\n\tlet (SHA256, _) = Hosted::Digest::Stream::Read(Path).expect(\"read\");\n\n\tSHA256\n}\n",
	);

	let Clean_Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Clean.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Clean_Outcome.Counts().Error, 0, "{:?}", Clean_Outcome.Results);

	assert!(Clean_Outcome.Results.iter().any(|Each| {
		Each.Level == Report::Level::Pass
			&& Each.Check == "no-whole-file-hash-compare-reads"
	}));

	TestSupport::Scratch::Clean::Fn(&Dirty);

	TestSupport::Scratch::Clean::Fn(&Clean);
}

#[test]
fn provenance_generated_marker_scan_flags_stale_paths_and_markers_with_regen_guidance() {

	use Check::Provenance::Scan_Generated;

	let Fixture = Scratch("provenance-generated-markers");

	Write_Fixture(
		&Fixture,

		"Element/Common/Configuration/Source/Generated/Contract/CrossLanguage.rs",

		"// Generated by Maintain Codegen DTO; do not edit.\n// Source: Element/Maintain/Codegen/Source/Contract/Facts.rs\n// Duplicate source: Element/Maintain/Codegen/Source/Contract/Facts.rs\n// Fresh: Element/Common/Configuration/Source/Generated/ServiceRegistry.rs\n/// stale marker mentions BTreeMap.\n// Ignored build path: Element/Sky/Target/Manifest.json\n// Ignored lowercase build path: Element/Sky/target/Manifest.json\n// Ignored parent path: Element/../Outside.rs\n// Ignored placeholder: Element/Example/<Name>.rs\n// Ignored glob: Element/Mountain/app-icon*.svg\n// Ignored question glob: Element/Example/File?.rs\n// Ignored bracket glob: Element/Example/[A-Z].rs\n// Ignored embedded prefix: xElement/Should/Not/Match.rs\n// Ignored embedded prefix: collapseElement/Notification\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Common/Configuration/Source/Generated/ServiceRegistry.rs",

		"// Generated by Maintain Codegen Services; do not edit.\n// Fresh: Element/Common/Configuration/Source/Generated/ServiceRegistry.rs\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Common/Configuration/Source/Generated/Contract.rs",

		"// Generated by Maintain Codegen DTO; do not edit.\n// Module: Element/Maintain/Codegen/Source/Contract/{Facts,Families}\n// Fresh module: Element/Common/Configuration/Source/Generated/ServiceRegistry\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Authentication.d.ts",

		"// Generated by Maintain Codegen DTO; do not edit.\n// Common DTO declarations generated from Element/Maintain/Derive/Source/DTO/Manifest.\n// Fresh module: Element/Common/Configuration/Source/Generated/ServiceRegistry\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Certificate.json",

		"{\n  \"Schema\": \"Land.Certificate/1\",\n  \"Inputs\": [\n    { \"Path\": \"Element/Maintain/Codegen/Source/Contract/Facts.rs\" }\n  ]\n}\n",
	);

	Write_Fixture(
		&Fixture,

		".config/land/generated/ownership/Ownership.toml",

		"# Generated by Maintain Ownership (vownership/1); do not edit.\nSchema = \"Land.Ownership/1\"\nSource = \"Element/Maintain/Codegen/Source/Sync.rs\"\n",
	);

	let Scan = Scan_Generated(&Fixture);

	assert_eq!(Scan.Scanned, 6, "{Scan:?}");

	let Stale_Path:Vec<&Check::Provenance::Generated_Finding> = Scan
		.Findings
		.iter()
		.filter(|Each| Each.Check == "generated-stale-path")
		.collect();

	assert_eq!(Stale_Path.len(), 5, "{:?}", Scan.Findings);

	let Cross = Stale_Path
		.iter()
		.find(|Each| Each.Output.ends_with("Contract/CrossLanguage.rs"))
		.expect("cross-language stale path");

	assert!(
		Cross.Detail.contains("Element/Maintain/Codegen/Source/Contract/Facts.rs"),

		"{:?}",

		Cross
	);

	assert!(
		Cross.Detail.contains("cargo run -q -p Maintain -- Codegen DTO"),

		"{:?}",

		Cross
	);

	assert!(!Cross.Detail.contains("Element/Sky/Target"), "{:?}", Cross);

	assert!(!Cross.Detail.contains("<Name>"), "{:?}", Cross);

	assert!(!Cross.Detail.contains("app-icon"), "{:?}", Cross);

	assert!(!Cross.Detail.contains("Element/Sky/target"), "{:?}", Cross);

	assert!(!Cross.Detail.contains("Outside"), "{:?}", Cross);

	assert_eq!(
		Cross
			.Detail
			.matches("Element/Maintain/Codegen/Source/Contract/Facts.rs")
			.count(),

		1,

		"{:?}",

		Cross
	);

	assert!(!Cross.Detail.contains("Should/Not/Match"), "{:?}", Cross);

	assert!(!Cross.Detail.contains("Notification"), "{:?}", Cross);

	assert!(!Cross.Detail.contains("File?"), "{:?}", Cross);

	assert!(!Cross.Detail.contains("[A-Z]"), "{:?}", Cross);

	let Module = Stale_Path
		.iter()
		.find(|Each| Each.Output.ends_with("Generated/Contract.rs"))
		.expect("contract module stale path");

	assert!(
		Module.Detail.contains("Element/Maintain/Codegen/Source/Contract"),

		"{:?}",

		Module
	);

	assert!(
		Module.Detail.contains("cargo run -q -p Maintain -- Codegen DTO"),

		"{:?}",

		Module
	);

	let Dto = Stale_Path
		.iter()
		.find(|Each| Each.Output.ends_with("DTO/Authentication.d.ts"))
		.expect("d.ts module stale path");

	assert!(
		Dto.Detail.contains("Element/Maintain/Derive/Source/DTO/Manifest"),

		"{:?}",

		Dto
	);

	assert!(
		Dto.Detail.contains("cargo run -q -p Maintain -- Codegen DTO"),

		"{:?}",

		Dto
	);

	let Certificate = Stale_Path
		.iter()
		.find(|Each| Each.Output.ends_with("DTO/Certificate.json"))
		.expect("certificate stale path");

	assert!(
		Certificate
			.Detail
			.contains("Element/Maintain/Codegen/Source/Contract/Facts.rs"),

		"{:?}",

		Certificate
	);

	assert!(
		Certificate
			.Detail
			.contains("cargo run -q -p Maintain -- Codegen DTO"),

		"{:?}",

		Certificate
	);

	let Ownership = Stale_Path
		.iter()
		.find(|Each| Each.Output.ends_with("ownership/Ownership.toml"))
		.expect("ownership stale path");

	assert!(
		Ownership.Detail.contains("Element/Maintain/Codegen/Source/Sync.rs"),

		"{:?}",

		Ownership
	);

	assert!(
		Ownership.Detail.contains("cargo run -q -p Maintain -- Ownership"),

		"{:?}",

		Ownership
	);

	assert!(
		!Scan.Findings.iter().any(|Each| {
			Each.Detail
				.contains("Element/Common/Configuration/Source/Generated/ServiceRegistry")
		}),

		"{:?}",

		Scan.Findings
	);

	let Stale_Marker:Vec<&Check::Provenance::Generated_Finding> = Scan
		.Findings
		.iter()
		.filter(|Each| Each.Check == "generated-stale-marker")
		.collect();

	assert_eq!(Stale_Marker.len(), 1, "{:?}", Scan.Findings);

	assert!(
		Stale_Marker[0].Output.ends_with("Contract/CrossLanguage.rs"),

		"{:?}",

		Stale_Marker[0]
	);

	assert!(Stale_Marker[0].Detail.contains("BTreeMap"), "{:?}", Stale_Marker[0]);

	assert!(
		Stale_Marker[0]
			.Detail
			.contains("cargo run -q -p Maintain -- Codegen DTO"),

		"{:?}",

		Stale_Marker[0]
	);

	assert!(
		!Scan.Findings.iter().any(|Each| Each.Output.ends_with("ServiceRegistry.rs")),

		"{:?}",

		Scan.Findings
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn provenance_generated_scan_negative_controls_cover_directories_json_toml_and_module_siblings() {

	use Check::Provenance::Scan_Generated;

	let Fixture = Scratch("provenance-generated-negative-controls");

	Write_Fixture(
		&Fixture,

		"Element/Common/Configuration/Source/Generated/ServiceRegistry.rs",

		"// Generated by Maintain Codegen Services; do not edit.\n// Fresh: Element/Common/Configuration/Source/Generated/ServiceRegistry.rs\n// Fresh split: Element/Maintain/RunSwitch/Source/Apply.rs\n// Fresh split: Element/Maintain/BuildVariable/Source/Build/CompilerEnvironmentVariable.rs\n// Fresh split: Element/Maintain/BuildFallback/Source/Name.rs\n// Fresh split: Element/Maintain/BuildTarget/Source/Detect.rs\n// Fresh split: Element/Maintain/RunArgument/Source/Library.rs\n// Fresh split: Element/Maintain/RunFallback/Source/Switch.rs\n// Fresh split: Element/Maintain/RunVariable/Source/DirEnvironmentVariable.rs\n// Fresh split: Element/Maintain/DocumentationCore/Source/Policy.rs\n// Fresh split: Element/Maintain/MaintainDeclaration/Source/Assembly.rs\n",
	);

	for Split in [
		"Element/Maintain/RunSwitch/Source/Apply.rs",

		"Element/Maintain/BuildVariable/Source/Build/CompilerEnvironmentVariable.rs",

		"Element/Maintain/BuildFallback/Source/Name.rs",

		"Element/Maintain/BuildTarget/Source/Detect.rs",

		"Element/Maintain/RunArgument/Source/Library.rs",

		"Element/Maintain/RunFallback/Source/Switch.rs",

		"Element/Maintain/RunVariable/Source/DirEnvironmentVariable.rs",

		"Element/Maintain/DocumentationCore/Source/Policy.rs",

		"Element/Maintain/MaintainDeclaration/Source/Assembly.rs",
	] {
		Write_Fixture(&Fixture, Split, "// Fresh split source; not a declared generated output.\n");
	}

	Write_Fixture(
		&Fixture,

		"Element/Common/TypeScript/Generated/Contract/CrossLanguage/CodecRuntime.ts",

		"// Generated by Maintain Codegen DTO; do not edit.\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Common/TypeScript/Generated/EnvironmentRegistry/Hosted/Nested.ts",

		"// Generated by Maintain EnvironmentRegistry; do not edit.\n// Fresh module: Element/Common/TypeScript/Generated/Contract/CrossLanguage/CodecRuntime\n// Fresh selector: Element/Common/TypeScript/Generated/Contract/CrossLanguage/{CodecRuntime,Shared}\n// Fresh tsx module: Element/Maintain/CodegenContract/Source/Contract/Fresh\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/CodegenContract/Source/Contract/Fresh.tsx",

		"// Fresh tsx sibling target; not a declared generated output.\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Fresh.d.ts",

		"// Generated by Maintain Codegen DTO; do not edit.\n// Fresh module: Element/Common/TypeScript/Generated/Contract/CrossLanguage/CodecRuntime\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Fresh.json",

		"{\n  \"Schema\": \"Land.Certificate/1\",\n  \"Inputs\": [\n    { \"Path\": \"Element/Common/Configuration/Source/Generated/ServiceRegistry.rs\" }\n  ]\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Vine/Configuration/Generated/Protocol.proto",

		"syntax = \"proto3\";\n// Generated by Maintain Codegen Protocol; do not edit.\n// Fresh: Element/Common/Configuration/Source/Generated/ServiceRegistry.rs\n",
	);

	Write_Fixture(
		&Fixture,

		".npmrc",

		"# Generated by Maintain Template; do not edit.\n# Fresh: Element/Common/Configuration/Source/Generated/ServiceRegistry.rs\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/README.md",

		"# Land\n// Current words: BTreeMaps HashMapLike MyBTreeMap btreemap\n\nFresh: Element/Common/Configuration/Source/Generated/ServiceRegistry.rs\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Common/TypeScript/Generated/EnvironmentRegistry/Target/Stale.ts",

		"// Skipped build directory under a declared output; stale path: Element/Maintain/Codegen/Source/Contract/Facts.rs\n// Retired marker: Maintain::Codegen::Generator::Services::Record::Manifest\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Common/TypeScript/Generated/EnvironmentRegistry/Asset.png",

		"stale path Element/Maintain/Codegen/Source/Contract/Facts.rs; retired marker Maintain::Codegen::Generator::Services::Record::Manifest\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Common/TypeScript/Generated/EnvironmentRegistry/.git/Stale.ts",

		"// Skipped git directory under a declared output; stale path: Element/Maintain/Codegen/Source/Contract/Facts.rs\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Common/TypeScript/Generated/EnvironmentRegistry/target/Stale.ts",

		"// Skipped target directory under a declared output; stale path: Element/Maintain/Codegen/Source/Contract/Facts.rs\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Target/product.json",

		"{\"Stale\":\"Element/Maintain/Codegen/Source/Contract/Facts.rs\",\"Retired\":\"Codegen::Generator::Surface::Policy::Authored\"}\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts#RouteFacts",

		"// Section selector output; skipped: Element/Maintain/Codegen/Source/Contract/Facts.rs\n// Retired marker: Codegen::Generator::Surface::Policy::Authored\n",
	);

	Write_Fixture(
		&Fixture,

		".config/land/generated/ownership/Ownership.toml",

		"# Generated by Maintain Ownership (vownership/1); do not edit.\nSchema = \"Land.Ownership/1\"\nSource = \"Element/Common/Configuration/Source/Generated/ServiceRegistry.rs\"\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Example/Generated/NotDeclared.ts",

		"// Not declared in the generator ledger; must not be scanned.\n// Stale path: Element/Maintain/Codegen/Source/Contract/Facts.rs\n// Retired marker: Codegen::Generator::Surface::Policy::Authored\n",
	);

	let Scan = Scan_Generated(&Fixture);

	assert_eq!(Scan.Scanned, 9, "{Scan:?}");

	assert!(Scan.Findings.is_empty(), "{:?}", Scan.Findings);

	assert!(Scan.Regen_Commands().is_empty(), "{:?}", Scan.Findings);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn provenance_generated_scan_flags_retired_module_markers_with_regen_guidance() {

	use Check::Provenance::Scan_Generated;

	let Fixture = Scratch("provenance-generated-module-markers");

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs",

		"// Generated by Maintain Codegen Transport; do not edit.\n//! the typed `Codegen::Generator::Surface::Policy::Authored` overrides.\n//! current `CodegenTransport::Output::Transport::SurfaceDescriptor::Policy::Authored` marker stays valid.\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Common/Configuration/Source/Generated/ServiceRegistry.rs",

		"// Generated by Maintain Codegen Services; do not edit.\n//! Projected from `Maintain::Codegen::Generator::Services::Record::Manifest` by `Maintain Codegen Services`;\n//! current `CodegenServices::Services::Record::Manifest` marker stays valid.\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Vine/Configuration/Generated/Protocol.proto",

		"syntax = \"proto3\";\n// Generated by Maintain Codegen Protocol; do not edit.\n// Stale source: Element/Maintain/Codegen/Source/Contract/Facts.rs\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Mountain/Configuration/Generated/Transport/Manifest.rs",

		"//! # Generated::Transport::Manifest: the generated transport manifest rows\n//! - `Derive::Transport::Project::Model::Classified` as generation-time rows.\n//! - current `DeriveTransport::Transport::Project::Model::Classified` marker stays valid.\n",
	);

	Write_Fixture(
		&Fixture,

		".npmrc",

		"# Generated by Maintain Template; do not edit.\n# Stale source: Element/Maintain/Codegen/Source/Contract/Facts.rs\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/README.md",

		"# Land\n// Stale marker mentions BTreeMap.\n\nStale path: Element/Maintain/Codegen/Source/Contract/Facts.rs\nRetired marker: Maintain::Codegen::Generator::Services::Record::Manifest\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Authentication.d.ts",

		"// Generated by Maintain Codegen DTO; do not edit.\n// Retired marker: Codegen::Generator::Surface::Policy::Authored\n// Current: CodegenTransport::Output::Transport::SurfaceDescriptor::Policy::Authored\n",
	);

	let Scan = Scan_Generated(&Fixture);

	assert_eq!(Scan.Scanned, 7, "{Scan:?}");

	let Markers:Vec<&Check::Provenance::Generated_Finding> = Scan
		.Findings
		.iter()
		.filter(|Each| Each.Check == "generated-stale-marker")
		.collect();

	let Paths:Vec<&Check::Provenance::Generated_Finding> = Scan
		.Findings
		.iter()
		.filter(|Each| Each.Check == "generated-stale-path")
		.collect();

	assert_eq!(Markers.len(), 6, "{:?}", Scan.Findings);

	assert_eq!(Paths.len(), 3, "{:?}", Scan.Findings);

	let Surface = Markers
		.iter()
		.find(|Each| Each.Output.ends_with("Generated/Transport/SurfaceDescriptor.rs"))
		.expect("surface module marker");

	assert!(
		Surface
			.Detail
			.contains("Codegen::Generator::Surface::Policy::"),

		"{:?}",

		Surface
	);

	assert!(!Surface.Detail.contains("CodegenSurface::"), "{:?}", Surface);

	assert!(
		Surface
			.Detail
			.contains("cargo run -q -p Maintain -- Codegen Transport"),

		"{:?}",

		Surface
	);

	assert!(
		Surface.Detail.contains("Maintain Codegen Transport"),

		"{:?}",

		Surface
	);

	assert!(
		Surface.Detail.contains("Maintain.Codegen.Transport"),

		"{:?}",

		Surface
	);

	assert_eq!(
		Surface.Regen,

		"cargo run -q -p Maintain -- Codegen Transport"
	);

	let Services = Markers
		.iter()
		.find(|Each| Each.Output.ends_with("Generated/ServiceRegistry.rs"))
		.expect("services module marker");

	assert!(Services.Detail.contains("Maintain::Codegen::"), "{:?}", Services);

	assert!(
		Services
			.Detail
			.contains("Codegen::Generator::Services::Record::Manifest"),

		"{:?}",

		Services
	);

	assert!(!Services.Detail.contains("CodegenServices::"), "{:?}", Services);

	assert!(
		Services
			.Detail
			.contains("cargo run -q -p Maintain -- Codegen Services"),

		"{:?}",

		Services
	);

	assert!(
		Services.Detail.contains("Maintain Codegen Services"),

		"{:?}",

		Services
	);

	assert!(
		Services.Detail.contains("Maintain.Codegen.Services"),

		"{:?}",

		Services
	);

	let Transport = Markers
		.iter()
		.find(|Each| Each.Output.ends_with("Generated/Transport/Manifest.rs"))
		.expect("transport module marker");

	assert!(
		Transport.Detail.contains("Derive::Transport::"),

		"{:?}",

		Transport
	);

	assert!(
		!Transport.Detail.contains("DeriveTransport::"),

		"{:?}",

		Transport
	);

	assert!(
		Transport
			.Detail
			.contains("cargo run -q -p Maintain -- Codegen Transport"),

		"{:?}",

		Transport
	);

	assert!(
		Transport.Detail.contains("Maintain Codegen Transport"),

		"{:?}",

		Transport
	);

	assert!(
		Transport.Detail.contains("Maintain.Codegen.Transport"),

		"{:?}",

		Transport
	);

	let Protocol = Paths
		.iter()
		.find(|Each| Each.Output.ends_with("Generated/Protocol.proto"))
		.expect("protocol stale path");

	assert!(
		Protocol
			.Detail
			.contains("Element/Maintain/Codegen/Source/Contract/Facts.rs"),

		"{:?}",

		Protocol
	);

	assert!(
		Protocol
			.Detail
			.contains("cargo run -q -p Maintain -- Codegen Protocol"),

		"{:?}",

		Protocol
	);

	assert!(
		Protocol.Detail.contains("Maintain Codegen Protocol"),

		"{:?}",

		Protocol
	);

	assert!(
		Protocol.Detail.contains("Maintain.Codegen.Protocol"),

		"{:?}",

		Protocol
	);

	let Npmrc = Paths
		.iter()
		.find(|Each| Each.Output.ends_with(".npmrc"))
		.expect("npmrc stale path");

	assert!(
		Npmrc
			.Detail
			.contains("Element/Maintain/Codegen/Source/Contract/Facts.rs"),

		"{:?}",

		Npmrc
	);

	assert!(
		Npmrc
			.Detail
			.contains("cargo run -q -p Maintain -- Template"),

		"{:?}",

		Npmrc
	);

	assert!(
		Npmrc.Detail.contains("Maintain Template"),

		"{:?}",

		Npmrc
	);

	assert!(
		Npmrc.Detail.contains("Maintain.Template"),

		"{:?}",

		Npmrc
	);

	let Readme_Marker = Markers
		.iter()
		.find(|Each| Each.Output.ends_with("Element/README.md"))
		.expect("markdown retired marker");

	assert!(
		Readme_Marker.Detail.contains("Maintain::Codegen::"),

		"{:?}",

		Readme_Marker
	);

	assert!(
		Readme_Marker
			.Detail
			.contains("Codegen::Generator::Services::Record::Manifest"),

		"{:?}",

		Readme_Marker
	);

	assert!(
		Readme_Marker
			.Detail
			.contains("cargo run -q -p Maintain -- Template"),

		"{:?}",

		Readme_Marker
	);

	assert!(
		Readme_Marker.Detail.contains("Maintain Template"),

		"{:?}",

		Readme_Marker
	);

	assert!(
		Readme_Marker.Detail.contains("Maintain.Template"),

		"{:?}",

		Readme_Marker
	);

	let Readme_Map = Markers
		.iter()
		.find(|Each| {
			Each.Output.ends_with("Element/README.md")

				&& Each.Detail.contains("BTreeMap")
		})
		.expect("markdown std-map marker");

	assert!(
		Readme_Map
			.Detail
			.contains("cargo run -q -p Maintain -- Template"),

		"{:?}",

		Readme_Map
	);

	assert!(
		Readme_Map.Detail.contains("Maintain.Template"),

		"{:?}",

		Readme_Map
	);

	let Dts = Markers
		.iter()
		.find(|Each| Each.Output.ends_with("DTO/Authentication.d.ts"))
		.expect("d.ts retired marker");

	assert!(
		Dts.Detail.contains("Codegen::Generator::Surface::Policy::"),

		"{:?}",

		Dts
	);

	assert!(!Dts.Detail.contains("CodegenSurface::"), "{:?}", Dts);

	assert!(
		Dts.Detail
			.contains("cargo run -q -p Maintain -- Codegen DTO"),

		"{:?}",

		Dts
	);

	assert!(
		Dts.Detail.contains("Maintain.Codegen.DTO"),

		"{:?}",

		Dts
	);

	let Readme_Path = Paths
		.iter()
		.find(|Each| Each.Output.ends_with("Element/README.md"))
		.expect("markdown stale path");

	assert!(
		Readme_Path
			.Detail
			.contains("Element/Maintain/Codegen/Source/Contract/Facts.rs"),

		"{:?}",

		Readme_Path
	);

	assert!(
		Readme_Path
			.Detail
			.contains("cargo run -q -p Maintain -- Template"),

		"{:?}",

		Readme_Path
	);

	assert!(
		Readme_Path.Detail.contains("Maintain.Template"),

		"{:?}",

		Readme_Path
	);

	assert_eq!(
		Scan.Regen_Commands(),

		vec![
			"cargo run -q -p Maintain -- Template",

			"cargo run -q -p Maintain -- Codegen Services",

			"cargo run -q -p Maintain -- Codegen Transport",

			"cargo run -q -p Maintain -- Codegen Transport",

			"cargo run -q -p Maintain -- Codegen DTO",

			"cargo run -q -p Maintain -- Codegen Protocol",
		],

		"{:?}",

		Scan.Findings
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn provenance_generated_scan_flags_markers_in_json_and_toml_outputs() {

	use Check::Provenance::Scan_Generated;

	let Fixture = Scratch("provenance-generated-json-toml-markers");

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Certificate.json",

		"{\n  \"Schema\": \"Land.Certificate/1\",\n  \"Note\": \"Maintain::Codegen::Generator::Services::Record::Manifest\",\n  \"Current\": \"CodegenServices::Services::Record::Manifest\",\n  \"StaleMap\": \"BTreeMap\"\n}\n",
	);

	Write_Fixture(
		&Fixture,

		".config/land/generated/ownership/Ownership.toml",

		"# Generated by Maintain Ownership (vownership/1); do not edit.\nSchema = \"Land.Ownership/1\"\nNote = \"Codegen::Generator::Surface::Policy::Authored\"\nCurrent = \"CodegenTransport::Output::Transport::SurfaceDescriptor::Policy::Authored\"\nStaleMap = \"BTreeMap\"\n",
	);

	let Scan = Scan_Generated(&Fixture);

	assert_eq!(Scan.Scanned, 2, "{Scan:?}");

	let Markers:Vec<&Check::Provenance::Generated_Finding> = Scan
		.Findings
		.iter()
		.filter(|Each| Each.Check == "generated-stale-marker")
		.collect();

	assert_eq!(Markers.len(), 4, "{:?}", Scan.Findings);

	assert!(
		!Scan.Findings.iter().any(|Each| Each.Check == "generated-stale-path"),

		"{:?}",

		Scan.Findings
	);

	let Json = Markers
		.iter()
		.find(|Each| Each.Output.ends_with("DTO/Certificate.json"))
		.expect("json marker");

	assert!(Json.Detail.contains("Maintain::Codegen::"), "{:?}", Json);

	assert!(
		Json.Detail
			.contains("Codegen::Generator::Services::Record::Manifest"),

		"{:?}",

		Json
	);

	assert!(!Json.Detail.contains("CodegenServices::"), "{:?}", Json);

	assert!(
		Json.Detail
			.contains("cargo run -q -p Maintain -- Codegen DTO"),

		"{:?}",

		Json
	);

	assert!(Json.Detail.contains("Maintain.Codegen.DTO"), "{:?}", Json);

	let Toml = Markers
		.iter()
		.find(|Each| Each.Output.ends_with("ownership/Ownership.toml"))
		.expect("toml marker");

	assert!(
		Toml.Detail
			.contains("Codegen::Generator::Surface::Policy::"),

		"{:?}",

		Toml
	);

	assert!(!Toml.Detail.contains("CodegenSurface::"), "{:?}", Toml);

	assert!(
		Toml.Detail
			.contains("cargo run -q -p Maintain -- Ownership"),

		"{:?}",

		Toml
	);

	assert!(Toml.Detail.contains("Maintain.Ownership"), "{:?}", Toml);

	let Json_Map = Markers
		.iter()
		.find(|Each| {
			Each.Output.ends_with("DTO/Certificate.json")

				&& Each.Detail.contains("BTreeMap")
		})
		.expect("json std-map marker");

	assert!(
		Json_Map
			.Detail
			.contains("cargo run -q -p Maintain -- Codegen DTO"),

		"{:?}",

		Json_Map
	);

	assert!(
		Json_Map.Detail.contains("Maintain.Codegen.DTO"),

		"{:?}",

		Json_Map
	);

	let Toml_Map = Markers
		.iter()
		.find(|Each| {
			Each.Output.ends_with("ownership/Ownership.toml")

				&& Each.Detail.contains("BTreeMap")
		})
		.expect("toml std-map marker");

	assert!(
		Toml_Map
			.Detail
			.contains("cargo run -q -p Maintain -- Ownership"),

		"{:?}",

		Toml_Map
	);

	assert!(
		Toml_Map.Detail.contains("Maintain.Ownership"),

		"{:?}",

		Toml_Map
	);

	assert_eq!(
		Scan.Regen_Commands(),

		vec![
			"cargo run -q -p Maintain -- Ownership",

			"cargo run -q -p Maintain -- Codegen DTO",
		],

		"{:?}",

		Scan.Findings
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn provenance_generated_regen_commands_skip_empty_and_preserve_finding_order() {

	use Check::Provenance::{Generated_Finding, Generated_Scan};

	let Scan = Generated_Scan {
		Scanned:0,

		Findings:vec![
			Generated_Finding {
				Check:"generated-stale-path",

				Output:"Element/A.rs".to_string(),

				Regen:"cargo run -q -p Maintain -- Codegen DTO",

				Detail:String::new(),
			},

			Generated_Finding {
				Check:"generated-stale-path",

				Output:"Element/B.rs".to_string(),

				Regen:"",

				Detail:String::new(),
			},

			Generated_Finding {
				Check:"generated-stale-path",

				Output:"Element/C.rs".to_string(),

				Regen:"cargo run -q -p Maintain -- Codegen DTO",

				Detail:String::new(),
			},

			Generated_Finding {
				Check:"generated-stale-path",

				Output:"Element/D.rs".to_string(),

				Regen:"cargo run -q -p Maintain -- Ownership",

				Detail:String::new(),
			},
		],
	};

	assert_eq!(
		Scan.Regen_Commands(),

		vec![
			"cargo run -q -p Maintain -- Codegen DTO",

			"cargo run -q -p Maintain -- Ownership",
		],

		"{Scan:?}"
	);

	assert!(Generated_Scan::default().Regen_Commands().is_empty());

	assert_eq!(
		Scan.Regen_Summary().as_deref(),

		Some(
			"cargo run -q -p Maintain -- Codegen DTO; cargo run -q -p Maintain -- Ownership"
		),

		"{Scan:?}"
	);

	assert!(Generated_Scan::default().Regen_Summary().is_none());
}

#[test]
fn provenance_generated_regen_clause_guides_empty_command_to_producer_and_row() {

	use Check::Provenance::Regen_Clause;

	let Empty = Regen_Clause("Maintain Foo", "", "Maintain.Foo");

	assert!(Empty.contains("Maintain Foo"), "{Empty}");

	assert!(Empty.contains("Maintain.Foo"), "{Empty}");

	assert!(Empty.contains("declares no regeneration command"), "{Empty}");

	assert!(!Empty.contains("regenerate with ``"), "{Empty}");

	let Exact = Regen_Clause(
		"Maintain Foo",

		"cargo run -q -p Maintain -- Foo",

		"Maintain.Foo",
	);

	assert!(Exact.contains("cargo run -q -p Maintain -- Foo"), "{Exact}");

	assert!(Exact.contains("Maintain Foo"), "{Exact}");

	assert!(Exact.contains("Maintain.Foo"), "{Exact}");
}

#[test]
fn provenance_generated_scan_leaves_std_map_code_tokens_to_bbtree_adoption() {

	use Check::Provenance::Scan_Generated;

	let Fixture = Scratch("provenance-generated-code-token-separation");

	Write_Fixture(
		&Fixture,

		"Element/Common/Configuration/Source/Generated/ServiceRegistry.rs",

		"// Generated by Maintain Codegen Services; do not edit.\n// Retired marker: Codegen::Generator::Surface::Policy::Authored\n/// stale marker mentions BTreeMap.\npub fn Fn() { let _ = BTreeMap::<u8, u8>::new(); }\n",
	);

	let Scan = Scan_Generated(&Fixture);

	assert_eq!(Scan.Scanned, 1, "{Scan:?}");

	assert_eq!(Scan.Findings.len(), 1, "{:?}", Scan.Findings);

	let Marker = &Scan.Findings[0];

	assert_eq!(Marker.Check, "generated-stale-marker");

	assert!(
		Marker
			.Detail
			.contains("Codegen::Generator::Surface::Policy::"),

		"{:?}",

		Marker
	);

	assert!(!Marker.Detail.contains("std `BTreeMap`"), "{:?}", Marker);

	assert!(
		Marker
			.Detail
			.contains("cargo run -q -p Maintain -- Codegen Services"),

		"{:?}",

		Marker
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn provenance_generated_scan_covers_css_html_yaml_yml_outputs() {

	use Check::Provenance::Scan_Generated;

	let Fixture = Scratch("provenance-generated-text-extensions");

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Stale.css",

		"/* stale path: Element/Maintain/Codegen/Source/Contract/Facts.rs */\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Stale.html",

		"<!-- stale path: Element/Maintain/Codegen/Source/Contract/Facts.rs -->\nRetired marker: Codegen::Generator::Surface::Policy::Authored\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Stale.yaml",

		"stale: Element/Maintain/Codegen/Source/Contract/Facts.rs\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Stale.yml",

		"stale: Element/Maintain/Codegen/Source/Contract/Facts.rs\n",
	);

	let Scan = Scan_Generated(&Fixture);

	assert_eq!(Scan.Scanned, 4, "{Scan:?}");

	let Paths:Vec<&Check::Provenance::Generated_Finding> = Scan
		.Findings
		.iter()
		.filter(|Each| Each.Check == "generated-stale-path")
		.collect();

	let Markers:Vec<&Check::Provenance::Generated_Finding> = Scan
		.Findings
		.iter()
		.filter(|Each| Each.Check == "generated-stale-marker")
		.collect();

	assert_eq!(Paths.len(), 4, "{:?}", Scan.Findings);

	assert_eq!(Markers.len(), 1, "{:?}", Scan.Findings);

	for Suffix in [
		"DTO/Stale.css",

		"DTO/Stale.html",

		"DTO/Stale.yaml",

		"DTO/Stale.yml",
	] {
		assert!(
			Paths.iter().any(|Each| {
				Each.Output.ends_with(Suffix)

					&& Each
						.Detail
						.contains("Element/Maintain/Codegen/Source/Contract/Facts.rs")

					&& Each
						.Detail
						.contains("cargo run -q -p Maintain -- Codegen DTO")

						&& Each.Detail.contains("Maintain.Codegen.DTO")
			}),

			"missing stale path for {Suffix}: {:?}",

			Scan.Findings
		);
	}

	assert!(
		Markers[0].Output.ends_with("DTO/Stale.html")
			&& Markers[0]
				.Detail
				.contains("Codegen::Generator::Surface::Policy::")
			&& Markers[0]
				.Detail
				.contains("cargo run -q -p Maintain -- Codegen DTO"),

		"{:?}",

		Markers[0]
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn provenance_generated_scan_covers_tsx_outputs() {

	use Check::Provenance::Scan_Generated;

	let Fixture = Scratch("provenance-generated-tsx-outputs");

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Stale.tsx",

		"// stale path: Element/Maintain/Codegen/Source/Contract/Facts.rs\n// Retired marker: Codegen::Generator::Surface::Policy::Authored\nexport const Value = 1;\n",
	);

	let Scan = Scan_Generated(&Fixture);

	assert_eq!(Scan.Scanned, 1, "{Scan:?}");

	assert_eq!(Scan.Findings.len(), 2, "{:?}", Scan.Findings);

	let Path = Scan
		.Findings
		.iter()
		.find(|Each| Each.Check == "generated-stale-path")
		.expect("tsx stale path");

	assert!(Path.Output.ends_with("DTO/Stale.tsx"), "{:?}", Path);

	assert!(
		Path
			.Detail
			.contains("Element/Maintain/Codegen/Source/Contract/Facts.rs"),

		"{:?}",

		Path
	);

	assert!(
		Path.Detail
			.contains("cargo run -q -p Maintain -- Codegen DTO"),

		"{:?}",

		Path
	);

	let Marker = Scan
		.Findings
		.iter()
		.find(|Each| Each.Check == "generated-stale-marker")
		.expect("tsx retired marker");

	assert!(Marker.Output.ends_with("DTO/Stale.tsx"), "{:?}", Marker);

	assert!(
		Marker
			.Detail
			.contains("Codegen::Generator::Surface::Policy::"),

		"{:?}",

		Marker
	);

	assert!(
		Marker
			.Detail
			.contains("cargo run -q -p Maintain -- Codegen DTO"),

		"{:?}",

		Marker
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn provenance_generated_scan_flags_markers_in_proto_npmrc_css_yaml_yml_outputs() {

	use Check::Provenance::Scan_Generated;

	let Fixture = Scratch("provenance-generated-more-extension-markers");

	Write_Fixture(
		&Fixture,

		"Element/Vine/Configuration/Generated/Protocol.proto",

		"syntax = \"proto3\";\n// Retired marker: Codegen::Generator::Surface::Policy::Authored\n// Current: CodegenTransport::Output::Transport::SurfaceDescriptor::Policy::Authored\n",
	);

	Write_Fixture(
		&Fixture,

		".npmrc",

		"# Retired marker: Maintain::Codegen::Generator::Services::Record::Manifest\n# Current: CodegenServices::Services::Record::Manifest\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Stale.css",

		"/* Retired marker: Codegen::Generator::Surface::Policy::Authored */\n/* Current: CodegenTransport::Output::Transport::SurfaceDescriptor::Policy::Authored */\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Stale.yaml",

		"retired: Codegen::Generator::Surface::Policy::Authored\ncurrent: CodegenTransport::Output::Transport::SurfaceDescriptor::Policy::Authored\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sky/Source/Generated/DTO/Stale.yml",

		"retired: Codegen::Generator::Surface::Policy::Authored\ncurrent: CodegenTransport::Output::Transport::SurfaceDescriptor::Policy::Authored\n",
	);

	let Scan = Scan_Generated(&Fixture);

	assert_eq!(Scan.Scanned, 5, "{Scan:?}");

	assert_eq!(Scan.Findings.len(), 5, "{:?}", Scan.Findings);

	assert!(!Scan.Findings.iter().any(|Each| Each.Check == "generated-stale-path"), "{:?}", Scan.Findings);

	fn Find<'a>(
		Scan:&'a Check::Provenance::Generated_Scan,

		Suffix:&str,
	) -> &'a Check::Provenance::Generated_Finding {
		Scan.Findings
			.iter()
			.find(|Each| Each.Output.ends_with(Suffix))
			.unwrap_or_else(|| panic!("missing {Suffix}: {:?}", Scan.Findings))
	}

	let Proto = Find(&Scan, "Generated/Protocol.proto");

	assert!(Proto.Detail.contains("Codegen::Generator::Surface::Policy::"), "{:?}", Proto);

	assert!(!Proto.Detail.contains("CodegenSurface::"), "{:?}", Proto);

	assert!(Proto.Detail.contains("cargo run -q -p Maintain -- Codegen Protocol"), "{:?}", Proto);

	assert!(Proto.Detail.contains("Maintain.Codegen.Protocol"), "{:?}", Proto);

	let Npmrc = Find(&Scan, ".npmrc");

	assert!(Npmrc.Detail.contains("Maintain::Codegen::"), "{:?}", Npmrc);

	assert!(
		Npmrc.Detail
			.contains("Codegen::Generator::Services::Record::Manifest"),

		"{:?}",

		Npmrc
	);

	assert!(!Npmrc.Detail.contains("CodegenServices::"), "{:?}", Npmrc);

	assert!(Npmrc.Detail.contains("cargo run -q -p Maintain -- Template"), "{:?}", Npmrc);

	assert!(Npmrc.Detail.contains("Maintain.Template"), "{:?}", Npmrc);

	for Suffix in ["DTO/Stale.css", "DTO/Stale.yaml", "DTO/Stale.yml"] {
		let Each = Find(&Scan, Suffix);

		assert!(Each.Detail.contains("Codegen::Generator::Surface::Policy::"), "{:?}", Each);

		assert!(!Each.Detail.contains("CodegenSurface::"), "{:?}", Each);

		assert!(
			Each.Detail
				.contains("cargo run -q -p Maintain -- Codegen DTO"),

			"{:?}",

			Each
		);

		assert!(Each.Detail.contains("Maintain.Codegen.DTO"), "{:?}", Each);
	}

	assert_eq!(
		Scan.Regen_Commands(),

		vec![
			"cargo run -q -p Maintain -- Template",

			"cargo run -q -p Maintain -- Codegen DTO",

			"cargo run -q -p Maintain -- Codegen Protocol",
		],

		"{:?}",

		Scan.Findings
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn registry_metadata_paths_exist_and_have_no_retired_split_roots() {

	const Retired:&[&str] = &[
		"Element/Maintain/Codegen/Source/",

		"Element/Maintain/CodegenGenerator/",

		"Element/Maintain/Generator/Source/Registry",

		"Element/Maintain/CodegenProduct/Source/ProductIdentity.ts",

		"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/",

		"Element/Maintain/CodegenContract/Source/Generator",

		"Element/Maintain/CodegenContract/Source/Derivation",

		"Element/Maintain/CodegenOutput/Source/Output/Tier",

		"Element/Maintain/CodegenOutput/Source/Output/Transport",

		"Element/Maintain/CodegenOutput/Source/Tier.ts",

		"Element/Maintain/Configuration/Source/Boundary",

		"Element/Maintain/Configuration/Source/Container",

		"Element/Maintain/Configuration/Source/DecisionPolicy",

		"Element/Maintain/Configuration/Source/Dependency",

		"Element/Maintain/Configuration/Source/Fixture",

		"Element/Maintain/Configuration/Source/Manifest",

		"Element/Maintain/Configuration/Source/Mine",

		"Element/Maintain/Configuration/Source/Plan",

		"Element/Maintain/Configuration/Source/Receipt",

		"Element/Maintain/Configuration/Source/Reconcile",

		"Element/Maintain/Configuration/Source/Resolve",

		"Element/Maintain/Configuration/Source/Serve",

		"Element/Maintain/Configuration/Source/ServiceGraph",

		"Element/Maintain/Configuration/Source/StateAuthority",

		"Element/Maintain/Configuration/Source/Transfer",

		"Element/Maintain/Configuration/Source/Verify",

		"Element/Maintain/Configuration/Source/Viewer",

		"Element/Maintain/Configuration/Source/Watch",

		"Element/Maintain/Configuration/Source/Format",

		"Element/Maintain/Configuration/Source/Query",

		"Element/Maintain/Configuration/Source/Release",

		"Element/Maintain/Configuration/Source/Repository",

		"Element/Maintain/Configuration/Source/Derive",

		"Element/Maintain/Configuration/Source/PerformanceMetrics",

		"Element/Maintain/Configuration/Source/Knowledge/Ask",

		"Element/Maintain/Configuration/Source/Knowledge/Claim",

		"Element/Maintain/Configuration/Source/Knowledge/Cycle",

		"Element/Maintain/Configuration/Source/Knowledge/Dispatch",

		"Element/Maintain/Configuration/Source/Knowledge/Duplicate",

		"Element/Maintain/Configuration/Source/Knowledge/Flow",

		"Element/Maintain/Configuration/Source/Knowledge/Ingest",

		"Element/Maintain/Configuration/Source/Knowledge/Publish",

		"Element/Maintain/Configuration/Source/Knowledge/Reconcile",

		"Element/Maintain/Configuration/Source/Knowledge/Round",

		"Element/Maintain/Configuration/Source/Knowledge/Store",

		"Element/Maintain/Configuration/Source/Template/Stage",

		"Element/Maintain/Configuration/Source/Template/CargoConfig",

		"Element/Maintain/Configuration/Source/Template/TsconfigCheck",

		"Element/Maintain/Configuration/Source/Template/NPMrc",

		"Element/Maintain/Configuration/Source/Template/Index",

		"Element/Maintain/Configuration/Source/Template/Render",

		"Element/Maintain/Configuration/Source/Template/Model",

		"Element/Maintain/Configuration/Source/Performance/Metrics/Documentation",

		"Element/Maintain/Configuration/Source/Manual/JSON",

		"Element/Maintain/Configuration/Source/Manual/Lexeme",

		"Element/Maintain/Configuration/Source/Manual/Model",

		"Element/Maintain/Configuration/Source/Manual/Pages",

		"Element/Maintain/Configuration/Source/Manual/Paths",

		"Element/Maintain/Configuration/Source/Manual/Render",

		"Element/Maintain/Configuration/Source/Manual/Text",

		"Element/Maintain/Configuration/Source/Manual/Write",

		"Element/Maintain/Configuration/Source/Facts",

		"Element/Maintain/Configuration/Source/Tools/BuildConfig",

		"Element/Maintain/Configuration/Source/Tools/CoverageMatrix",

		"Element/Maintain/Configuration/Source/Tools/NLS",

		"Element/Maintain/Configuration/Source/Tools/PruneIncremental",

		"Element/Maintain/Configuration/Source/Tools/TauriConfig",

		"Element/Maintain/Configuration/Source/Tools/TauriGlobalAPI",

		"Element/Maintain/Configuration/Source/Tools/TauriScripts",

		"Element/Maintain/Configuration/Source/Configuration/Binary",

		"Element/Maintain/Configuration/Source/Configuration/CLI",

		"Element/Maintain/Configuration/Source/Configuration/Environment",

		"Element/Maintain/Configuration/Source/Configuration/Feature",

		"Element/Maintain/Configuration/Source/Configuration/Output",

		"Element/Maintain/Configuration/Source/Configuration/Parse",

		"Element/Maintain/Configuration/Source/Configuration/Template",

		"Element/Maintain/Configuration/Source/Performance/Catalog",

		"Element/Maintain/Configuration/Source/Performance/Contract",

		"Element/Maintain/Configuration/Source/Performance/Evaluate",

		"Element/Maintain/Configuration/Source/Performance/Model",

		"Element/Maintain/Configuration/Source/Performance/Store",

		"Element/Maintain/Configuration/Source/Census",

		"Element/Maintain/Configuration/Source/CLI/Eliminate",

		"Element/Maintain/Configuration/Source/Adapter",

		"Element/Maintain/Configuration/Source/Assembly",

		"Element/Maintain/Configuration/Source/Uses",

		"Element/Maintain/Configuration/Source/Documentation/Active",

		"Element/Maintain/Configuration/Source/Documentation/Header",

		"Element/Maintain/Configuration/Source/Documentation/Policy",

		"Element/Maintain/Configuration/Source/Documentation/Scope",

		"Element/Maintain/Configuration/Source/Documentation/Tree",

		"Element/Maintain/Configuration/Source/Documentation/Verb",

		"Element/Maintain/Configuration/Source/Documentation/_headers",

		"Element/Maintain/Configuration/Source/Run/Values/Fallback",

		"Element/Maintain/Configuration/Source/Run/Setup/Argument/Variable",

		"Element/Maintain/Configuration/Source/Run/Setup/Argument",

		"Element/Maintain/Configuration/Source/Run/Values/Environment/Switch",

		"Element/Maintain/Configuration/Source/Run/Entry/Error",

		"Element/Maintain/Configuration/Source/Run/Values/Environment/Render",

		"Element/Maintain/Configuration/Source/Run/Values/Environment/Merge/Workbench",

		"Element/Maintain/Configuration/Source/Run/Values/Environment/Merge/Filter",

		"Element/Maintain/Configuration/Source/Run/Values/Environment/Merge/Validate",

		"Element/Maintain/Configuration/Source/Run/Setup/Profile/Model",

		"Element/Maintain/Configuration/Source/Run/Setup/Config",

		"Element/Maintain/Configuration/Source/Run/Setup/Profile",

		"Element/Maintain/Configuration/Source/Run/Values",

		"Element/Maintain/Configuration/Source/Run/Lifecycle/Log",

		"Element/Maintain/Configuration/Source/Run/Lifecycle/Process/Orchestrate/Launch/Watcher",

		"Element/Maintain/Configuration/Source/Build/Contract/Argument/Variable",

		"Element/Maintain/Configuration/Source/Build/Contract/Fallback",

		"Element/Maintain/Configuration/Source/Build/Contract/Target",

		"Element/Maintain/Configuration/Source/Build/Contract/Environment",

		"Element/Maintain/Configuration/Source/Build/Contract/Manifest",

		"Element/Maintain/Configuration/Source/Build/Contract/Error",

		"Element/Maintain/Configuration/Source/Build/Contract/Argument",

		"Element/Maintain/Configuration/Source/Knowledge/Workaround",

		"Element/Maintain/Configuration/Source/Validate/Report",

		"Element/Maintain/Configuration/Source/Validate/Options",

		"Element/Maintain/Configuration/Source/Validate/Repository",

		"Element/Maintain/Configuration/Source/Validate/Parse",

		"Element/Maintain/Configuration/Source/LanguageAssociations/Model",

		"Element/Maintain/Configuration/Source/LanguageAssociations/Compute",

		"Element/Maintain/Configuration/Source/LanguageAssociations/Facts",

		"Element/Maintain/Configuration/Source/AssetTables/Model",

		"Element/Maintain/Configuration/Source/AssetTables/Compute",

		"Element/Maintain/Configuration/Source/AssetTables/Facts",

		"Element/Maintain/Configuration/Source/ContributionGraph/Model",

		"Element/Maintain/Configuration/Source/ContributionGraph/Facts",

		"Element/Maintain/Configuration/Source/VerificationMatrix/Model",

		"Element/Maintain/Configuration/Source/VerificationMatrix/Render",

		"Element/Maintain/Configuration/Source/VerificationMatrix/Evaluate",

		"Element/Maintain/Configuration/Source/VerificationMatrix/Registry",

		"Element/Maintain/Configuration/Source/FeatureMatrix/Contract",

		"Element/Maintain/Configuration/Source/FeatureMatrix/Cargo",

		"Element/Maintain/Configuration/Source/FeatureMatrix/Facts",

		"Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology",
	];

	let Is_Retired = |Path:&str| {
		Retired.iter().any(|Prefix| Path.starts_with(*Prefix))
	};

	assert!(Is_Retired("Element/Maintain/CodegenGenerator/Source/Foo.rs"));

	assert!(Is_Retired("Element/Maintain/CodegenContract/Source/Generator/DTO/Fn.rs"));

	assert!(Is_Retired("Element/Maintain/CodegenOutput/Source/Output/Tier.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Dependency/Drift.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/ServiceGraph/Check.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Derive/Foo.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/PerformanceMetrics/Metrics.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Template/Stage/Fn.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Template/Render.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Performance/Metrics/Documentation.rs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Manual.rs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Manual/Catalog.rs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Manual/Run.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Manual/Pages.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Facts.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Facts/Proactor.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Tools/NLS.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Tools/BuildConfig/Tests.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Configuration/Binary/Sign/Windows.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Configuration/Parse/KeyValue.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Configuration/Output/Format/Display.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Performance/Catalog.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Performance/Model.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Census/Walk.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/CLI/Eliminate/Process/Run.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Assembly.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Documentation/Policy.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Run/Values/Fallback/Switch.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Run/Setup/Argument/Variable/DirEnvironmentVariable.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Run/Setup/Argument.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Run/Values/Environment/Switch/Apply.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Run/Entry/Error.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Run/Values/Environment/Render/Format.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Run/Values/Environment/Merge/Workbench/Names.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Run/Values/Environment/Merge/Validate.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Run/Setup/Profile/Model/Entry.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Run/Setup/Config/New.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Run/Setup/Profile/Resolve/Load.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Run/Values/Environment/Merge/Resolve.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Run/Lifecycle/Log/Line/Start.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Run/Lifecycle/Process/Orchestrate/Launch/Watcher/Changed.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Watch/Skip.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Build/Contract/Argument/Variable/Build/CompilerEnvironmentVariable.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Build/Contract/Fallback/Name.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Build/Contract/Target/Detect.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Build/Contract/Environment/Plist.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Build/Contract/Manifest.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Build/Contract/Error.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Build/Contract/Argument.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Knowledge/Ask/Fn.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Knowledge/Publish.rs"));

	assert!(!Is_Retired("Element/Maintain/KnowledgeCore/Source/Ask.rs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Knowledge/Pages"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Validate/Report"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/LanguageAssociations/Model.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/LanguageAssociations/Compute.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/LanguageAssociations/Facts.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/AssetTables/Model.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/AssetTables/Compute.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/AssetTables/Facts.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/ContributionGraph/Model.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/ContributionGraph/Facts.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/VerificationMatrix/Model.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/VerificationMatrix/Render.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/VerificationMatrix/Evaluate.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/VerificationMatrix/Registry.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/FeatureMatrix/Contract.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/FeatureMatrix/Cargo.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/FeatureMatrix/Facts.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology/Model.rs"));

	assert!(Is_Retired("Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology.rs"));

	assert!(!Is_Retired("Element/Maintain/CodegenIdentity/Source/ProductIdentity.ts"));

	assert!(!Is_Retired("Element/Maintain/CodegenProduct/Source/Product.rs"));

	assert!(!Is_Retired("Element/Maintain/CodegenDTO/Source/Generator/DTO.rs"));

	assert!(!Is_Retired("Element/Maintain/CodegenTier/Source/Tier.rs"));

	assert!(!Is_Retired("Element/Maintain/Dependency/Source/Drift.rs"));

	assert!(!Is_Retired("Element/Maintain/ServiceGraph/Source/Check.rs"));

	assert!(!Is_Retired("Element/Maintain/ValidateModel/Source/Report.rs"));

	assert!(!Is_Retired("Element/Maintain/CodegenDTOModel/Source/Model.rs"));

	assert!(!Is_Retired("Element/Maintain/CodegenTransport/Source/Output/Transport.rs"));

	assert!(!Is_Retired("Element/Maintain/DeriveDTO/Source/DTO.rs"));

	assert!(!Is_Retired("Element/Maintain/DeriveTransport/Source/Transport.rs"));

	assert!(!Is_Retired("Element/Maintain/DeriveSkyChannel/Source/SkyChannel.rs"));

	assert!(!Is_Retired("Element/Maintain/DeriveHandler/Source/Handler.rs"));

	assert!(!Is_Retired("Element/Maintain/FeatureCore/Source/Registry.rs"));

	assert!(!Is_Retired("Element/Maintain/Generator/Source/Provenance.rs"));

	assert!(!Is_Retired("Element/Maintain/Boundary/Source/Check.rs"));

	assert!(!Is_Retired("Element/Maintain/Manifest/Source/Cargo.rs"));

	assert!(!Is_Retired("Element/Maintain/Scenario/Source/Cache.rs"));

	assert!(!Is_Retired("Element/Maintain/DecisionPolicy/Source/Gate.rs"));

	assert!(!Is_Retired("Element/Maintain/Grammar/Source/Template.rs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Registry.rs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Ownership"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Template"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Configuration"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Validate/Registry.rs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Knowledge/Placement"));

	assert!(!Is_Retired("Element/Maintain/TemplateCore/Source/Render.rs"));

	assert!(!Is_Retired("Element/Maintain/TemplateCore/Source/Stage.rs"));

	assert!(!Is_Retired("Element/Maintain/PerformanceDocumentation/Source/Library.rs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Template/Registry.rs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Template/Docs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Template/Profiles"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Template/Run"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Performance/Metrics/Certificate.rs"));

	assert!(!Is_Retired("Element/Maintain/Manual/Source/Pages.rs"));

	assert!(!Is_Retired("Element/Maintain/Facts/Source/Proactor.rs"));

	assert!(!Is_Retired("Element/Maintain/ToolsCore/Source/NLS.rs"));

	assert!(!Is_Retired("Element/Maintain/ConfigurationCore/Source/Binary/Sign/Windows.rs"));

	assert!(!Is_Retired("Element/Maintain/PerformanceCore/Source/Catalog.rs"));

	assert!(!Is_Retired("Element/Maintain/Census/Source/Walk.rs"));

	assert!(!Is_Retired("Element/Maintain/CLIEliminate/Source/Process/Run.rs"));

	assert!(!Is_Retired("Element/Maintain/MaintainDeclaration/Source/Assembly.rs"));

	assert!(!Is_Retired("Element/Maintain/DocumentationCore/Source/Policy.rs"));

	assert!(!Is_Retired("Element/Maintain/RunFallback/Source/Switch.rs"));

	assert!(!Is_Retired("Element/Maintain/RunVariable/Source/DirEnvironmentVariable.rs"));

	assert!(!Is_Retired("Element/Maintain/RunArgument/Source/Library.rs"));

	assert!(!Is_Retired("Element/Maintain/RunSwitch/Source/Apply.rs"));

	assert!(!Is_Retired("Element/Maintain/RunError/Source/Library.rs"));

	assert!(!Is_Retired("Element/Maintain/RunRender/Source/Format.rs"));

	assert!(!Is_Retired("Element/Maintain/RunWorkbench/Source/Names.rs"));

	assert!(!Is_Retired("Element/Maintain/RunMerge/Source/Validate.rs"));

	assert!(!Is_Retired("Element/Maintain/RunProfileModel/Source/Entry.rs"));

	assert!(!Is_Retired("Element/Maintain/RunConfig/Source/New.rs"));

	assert!(!Is_Retired("Element/Maintain/RunProfile/Source/Resolve/Load.rs"));

	assert!(!Is_Retired("Element/Maintain/LanguageAssociations/Source/Model.rs"));

	assert!(!Is_Retired("Element/Maintain/LanguageAssociations/Source/Compute.rs"));

	assert!(!Is_Retired("Element/Maintain/LanguageAssociations/Source/Facts.rs"));

	assert!(!Is_Retired("Element/Maintain/AssetTables/Source/Model.rs"));

	assert!(!Is_Retired("Element/Maintain/AssetTables/Source/Compute.rs"));

	assert!(!Is_Retired("Element/Maintain/AssetTables/Source/Facts.rs"));

	assert!(!Is_Retired("Element/Maintain/ContributionGraph/Source/Model.rs"));

	assert!(!Is_Retired("Element/Maintain/ContributionGraph/Source/Facts.rs"));

	assert!(!Is_Retired("Element/Maintain/VerificationMatrix/Source/Model.rs"));

	assert!(!Is_Retired("Element/Maintain/VerificationMatrix/Source/Render.rs"));

	assert!(!Is_Retired("Element/Maintain/VerificationMatrix/Source/Evaluate.rs"));

	assert!(!Is_Retired("Element/Maintain/VerificationMatrix/Source/Registry.rs"));

	assert!(!Is_Retired("Element/Maintain/FeatureMatrix/Source/Contract.rs"));

	assert!(!Is_Retired("Element/Maintain/FeatureMatrix/Source/Cargo.rs"));

	assert!(!Is_Retired("Element/Maintain/FeatureMatrix/Source/Facts.rs"));

	assert!(!Is_Retired("Element/Maintain/WorkspaceTopology/Source/Model.rs"));

	assert!(!Is_Retired("Element/Maintain/WorkspaceTopology/Source/Library.rs"));

	assert!(!Is_Retired("Element/Maintain/RunResolve/Source/Library.rs"));

	assert!(!Is_Retired("Element/Maintain/RunLog/Source/Line/Start.rs"));

	assert!(!Is_Retired("Element/Maintain/RunWatcher/Source/Changed.rs"));

	assert!(!Is_Retired("Element/Maintain/BuildVariable/Source/Build/CompilerEnvironmentVariable.rs"));

	assert!(!Is_Retired("Element/Maintain/BuildFallback/Source/Name.rs"));

	assert!(!Is_Retired("Element/Maintain/BuildTarget/Source/Detect.rs"));

	assert!(!Is_Retired("Element/Maintain/BuildEnvironment/Source/Plist.rs"));

	assert!(!Is_Retired("Element/Maintain/BuildManifest/Source/Library.rs"));

	assert!(!Is_Retired("Element/Maintain/BuildError/Source/Library.rs"));

	assert!(!Is_Retired("Element/Maintain/BuildArgument/Source/Library.rs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Performance/Metrics.rs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Performance/Gate.rs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Configuration/Profile.rs"));

	assert!(!Is_Retired("Element/Maintain/Configuration/Source/Configuration/Workbench.rs"));

	let Root = Root();

	let mut Declared:Vec<(String, String)> = Vec::new();

	let mut Registry_Gate_Refs:Vec<(String, String)> = Vec::new();

	let mut Owner_IDs:Vec<&str> = Vec::new();

	let mut Generator_IDs:Vec<&str> = Vec::new();

	let mut Derivation_IDs:Vec<&str> = Vec::new();

	let mut Artifact_IDs:Vec<&str> = Vec::new();

	let mut Row_IDs:Vec<&str> = Vec::new();

	let mut Generator_Owner_Refs:Vec<(String, String)> = Vec::new();

	let mut Generator_Regens:Vec<(String, String, String)> = Vec::new();

	for Row in ::GeneratorRegistry::Owners() {
		Owner_IDs.push(Row.Name);

		Declared.push((format!("owner {}", Row.Name), Row.Root.to_string()));
	}

	for Row in ::GeneratorRegistry::Generators() {
		Generator_IDs.push(Row.ID);

		Declared.push((format!("generator {}", Row.ID), Row.Source.to_string()));

		Generator_Owner_Refs.push((format!("generator {}", Row.ID), Row.Owner.to_string()));

		Generator_Regens.push((
			format!("generator {}", Row.ID),

			Row.Verb.to_string(),

			Row.Regen.to_string(),
		));

		if !Row.Gate.is_empty() {
			Registry_Gate_Refs.push((format!("generator {}", Row.ID), Row.Gate.to_string()));
		}

		if !Row.Certificate.is_empty() {
			Declared.push((format!("generator {}", Row.ID), Row.Certificate.to_string()));
		}

		for Path in Row.Inputs.iter().chain(Row.Outputs.iter()) {
			Declared.push((format!("generator {}", Row.ID), (*Path).to_string()));
		}
	}

	for Row in ::GeneratorRegistry::Derivations() {
		Derivation_IDs.push(Row.ID);

		Declared.push((format!("derivation {}", Row.ID), Row.Ledger.Source.to_string()));

		if !Row.Ledger.Gate.is_empty() {
			Registry_Gate_Refs.push((format!("derivation {}", Row.ID), Row.Ledger.Gate.to_string()));
		}

		if !Row.Ledger.Certificate.is_empty() {
			Declared.push((format!("derivation {}", Row.ID), Row.Ledger.Certificate.to_string()));
		}

		for Path in Row.Ledger.Inputs.iter().chain(Row.Ledger.Outputs.iter()) {
			Declared.push((format!("derivation {}", Row.ID), (*Path).to_string()));
		}
	}

	for Row in ::GeneratorRegistry::Other_Artifacts() {
		Artifact_IDs.push(Row.Ledger.ID);

		Declared.push((format!("artifact {}", Row.Ledger.ID), Row.Ledger.Source.to_string()));

		if !Row.Ledger.Gate.is_empty() {
			Registry_Gate_Refs.push((format!("artifact {}", Row.Ledger.ID), Row.Ledger.Gate.to_string()));
		}

		if !Row.Ledger.Certificate.is_empty() {
			Declared.push((format!("artifact {}", Row.Ledger.ID), Row.Ledger.Certificate.to_string()));
		}

		for Path in Row.Ledger.Inputs.iter().chain(Row.Ledger.Outputs.iter()) {
			Declared.push((format!("artifact {}", Row.Ledger.ID), (*Path).to_string()));
		}
	}

	let mut Registered_Sources:Vec<&str> = Vec::new();

	for Row in ::GeneratorRegistry::Generators() {
		Registered_Sources.push(Row.Source);

		Registered_Sources.extend(Row.Renderers.iter().copied());
	}

	for Row in ::GeneratorRegistry::Derivations() {
		Registered_Sources.push(Row.Ledger.Source);

		Registered_Sources.extend(Row.Ledger.Renderers.iter().copied());
	}

	for Row in ::GeneratorRegistry::Other_Artifacts() {
		Registered_Sources.push(Row.Ledger.Source);

		Registered_Sources.extend(Row.Ledger.Renderers.iter().copied());
	}

	assert!(!Registered_Sources.is_empty());

	let mut Unregistered_Emission_Sources:Vec<&str> = Vec::new();

	let mut Exemption_Keys:Vec<String> = Vec::new();

	for Row in ::GeneratorRegistry::Emission_Exemptions() {
		Declared.push((format!("emission exemption {}", Row.Source), Row.Source.to_string()));

		if !Registered_Sources.contains(&Row.Source) { Unregistered_Emission_Sources.push(Row.Source); }

		Exemption_Keys.push(format!("{}:{}", Row.Source, Row.Pattern.Label()));
	}

	let mut Baseline_Keys:Vec<String> = Vec::new();

	for Row in ::GeneratorRegistry::Emission_Baselines() {
		Declared.push((format!("emission baseline {}", Row.Source), Row.Source.to_string()));

		assert!(Row.Count > 0, "emission baseline `{}` pattern `{}` must have a positive Count", Row.Source, Row.Pattern.Label());

		if !Registered_Sources.contains(&Row.Source) { Unregistered_Emission_Sources.push(Row.Source); }

		Baseline_Keys.push(format!("{}:{}", Row.Source, Row.Pattern.Label()));
	}

	assert!(
		Unregistered_Emission_Sources.is_empty(),

		"emission exemptions/baseline rows must name registered ledger sources: {Unregistered_Emission_Sources:?}"
	);

	let Exemption_Total = Exemption_Keys.len();

	Exemption_Keys.sort();

	Exemption_Keys.dedup();

	assert_eq!(Exemption_Keys.len(), Exemption_Total, "emission exemptions contain duplicate source/pattern rows");

	let Baseline_Total = Baseline_Keys.len();

	Baseline_Keys.sort();

	Baseline_Keys.dedup();

	assert_eq!(Baseline_Keys.len(), Baseline_Total, "emission baseline contains duplicate source/pattern rows");

	let Validator_Names:Vec<&str> = LibraryMaintain::Registry::Validators().iter().map(|Row| Row.Name).collect();

	let Gate_Names:Vec<&str> = LibraryMaintain::Registry::Derivation_Gates().iter().map(|Row| Row.Name).collect();

	let Matrix_Gate_Names:Vec<&str> = ::VerificationMatrix::Registry::Gate_Inputs().iter().map(|Row| Row.Name).collect();

	assert!(!Validator_Names.is_empty() && !Gate_Names.is_empty() && !Matrix_Gate_Names.is_empty());

	let mut Unique_Validators = Validator_Names.clone();

	Unique_Validators.sort();

	Unique_Validators.dedup();

	assert_eq!(Unique_Validators.len(), Validator_Names.len(), "validator names contain duplicates");

	let mut Unique_Gates = Gate_Names.clone();

	Unique_Gates.sort();

	Unique_Gates.dedup();

	assert_eq!(Unique_Gates.len(), Gate_Names.len(), "gate names contain duplicates");

	let mut Unique_Matrix_Gates = Matrix_Gate_Names.clone();

	Unique_Matrix_Gates.sort();

	Unique_Matrix_Gates.dedup();

	assert_eq!(Unique_Matrix_Gates.len(), Matrix_Gate_Names.len(), "matrix gate input names contain duplicates");

	assert!(
		Validator_Names.iter().all(|Name| !Gate_Names.contains(Name)),

		"validator and gate names overlap"
	);

	assert!(
		Gate_Names.iter().all(|Name| !Matrix_Gate_Names.contains(Name)),

		"gate and matrix gate input names overlap"
	);

	assert!(
		Validator_Names.iter().all(|Name| !Matrix_Gate_Names.contains(Name)),

		"validator and matrix gate input names overlap"
	);

	assert!(!Registry_Gate_Refs.is_empty() && !Generator_Owner_Refs.is_empty());

	let Known_Gate_Names:Vec<&str> = Validator_Names
		.iter()
		.chain(Gate_Names.iter())
		.chain(Matrix_Gate_Names.iter())
		.copied()
		.collect();

	let Unknown_Registry_Gates:Vec<String> = Registry_Gate_Refs
		.iter()
		.filter(|(_, Gate)| !Known_Gate_Names.contains(&Gate.as_str()))
		.map(|(Declared_By, Gate)| format!("{Declared_By}: {Gate}"))
		.collect();

	assert!(
		Unknown_Registry_Gates.is_empty(),

		"generator registry rows reference unknown gates/validators: {Unknown_Registry_Gates:?}"
	);

	let Declared_Owner_Names:Vec<&str> = ::GeneratorRegistry::Owners().iter().map(|Row| Row.Name).collect();

	let Unknown_Generator_Owners:Vec<String> = Generator_Owner_Refs
		.iter()
		.filter(|(_, Owner)| !Declared_Owner_Names.contains(&Owner.as_str()))
		.map(|(Declared_By, Owner)| format!("{Declared_By}: {Owner}"))
		.collect();

	assert!(
		Unknown_Generator_Owners.is_empty(),

		"generator rows reference unknown owners: {Unknown_Generator_Owners:?}"
	);

	assert!(!Generator_Regens.is_empty());

	let Invalid_Regens:Vec<String> = Generator_Regens
		.iter()
		.filter(|(_, Verb, Regen)| {
			!Regen.starts_with("cargo run ")

				|| !Regen.contains(" -p Maintain -- ")

				|| (!Verb.is_empty() && !Regen.contains(Verb.as_str()))
		})
		.map(|(ID, Verb, Regen)| format!("{ID}: verb={Verb} regen={Regen}"))
		.collect();

	assert!(
		Invalid_Regens.is_empty(),

		"generator Regen commands must invoke Maintain and match their Verb: {Invalid_Regens:?}"
	);

	let mut Unknown_Gate_Refs:Vec<String> = Vec::new();

	let mut Missing_Test_Names:Vec<String> = Vec::new();

	for Row in ::VerificationMatrix::Registry::Rows() {
		Row_IDs.push(Row.ID);

		Declared.push((format!("matrix row {}", Row.ID), Row.Source.to_string()));

		for Each in Row.Structural_Gates {
			match Each.Kind {
				::VerificationMatrix::Model::Gate_Kind::Validator => {
					if !Validator_Names.contains(&Each.Name) {
						Unknown_Gate_Refs.push(format!("{}: validator {}", Row.ID, Each.Name));
					}
				}

				::VerificationMatrix::Model::Gate_Kind::Gate => {
					if !Gate_Names.contains(&Each.Name) && !Matrix_Gate_Names.contains(&Each.Name) {
						Unknown_Gate_Refs.push(format!("{}: gate {}", Row.ID, Each.Name));
					}
				}
			}
		}

		for Each in Row.Unit_Tests.iter().chain(Row.Vitest_Tests.iter()) {
			Declared.push((format!("matrix row {}", Row.ID), Each.Path.to_string()));

			let Test_Text = std::fs::read_to_string(Root.join(Each.Path)).unwrap_or_default();

			if !Test_Text.contains(Each.Name) {
				Missing_Test_Names.push(format!("{}: {}#{}", Row.ID, Each.Path, Each.Name));
			}
		}

		for Each in Row.Evidence {
			Declared.push((format!("matrix row {}", Row.ID), Each.Path.to_string()));
		}

		for Each in Row.Packaged_Probes {
			for Evidence in Each.Evidence {
				Declared.push((format!("matrix row {}", Row.ID), Evidence.Path.to_string()));
			}
		}

		for Each in Row.Negative_Controls {
			if Each.Reference.contains('/') {
				Declared.push((format!("matrix row {}", Row.ID), Each.Reference.to_string()));
			}
		}
	}

	assert!(
		Unknown_Gate_Refs.is_empty(),

		"verification matrix rows reference unknown validators/gates: {Unknown_Gate_Refs:?}"
	);

	let mut Owner_Inputs:Vec<(String, String)> = Vec::new();

	let mut Digest_Inputs:Vec<(String, String)> = Vec::new();

	for Row in LibraryMaintain::Registry::Validators() {
		for Input in Row.Inputs {
			if Input.Kind == ::GeneratorRegistry::Input_Kind::File {
				Declared.push((format!("validator {}", Row.Name), Input.Value.to_string()));
			}

			if Input.Kind == ::GeneratorRegistry::Input_Kind::Owner {
				Owner_Inputs.push((format!("validator {}", Row.Name), Input.Value.to_string()));
			}

			if Input.Kind == ::GeneratorRegistry::Input_Kind::Digest {
				Digest_Inputs.push((format!("validator {}", Row.Name), Input.Value.to_string()));
			}
		}
	}

	for Row in LibraryMaintain::Registry::Derivation_Gates() {
		for Input in Row.Inputs {
			if Input.Kind == ::GeneratorRegistry::Input_Kind::File {
				Declared.push((format!("gate {}", Row.Name), Input.Value.to_string()));
			}

			if Input.Kind == ::GeneratorRegistry::Input_Kind::Owner {
				Owner_Inputs.push((format!("gate {}", Row.Name), Input.Value.to_string()));
			}

			if Input.Kind == ::GeneratorRegistry::Input_Kind::Digest {
				Digest_Inputs.push((format!("gate {}", Row.Name), Input.Value.to_string()));
			}
		}
	}

	for Row in ::VerificationMatrix::Registry::Gate_Inputs() {
		assert!(!Row.Inputs.is_empty(), "matrix gate {} has no declared inputs", Row.Name);

		for Input in Row.Inputs {
			if Input.Kind == ::GeneratorRegistry::Input_Kind::File {
				Declared.push((format!("matrix gate {}", Row.Name), Input.Value.to_string()));
			}

			if Input.Kind == ::GeneratorRegistry::Input_Kind::Owner {
				Owner_Inputs.push((format!("matrix gate {}", Row.Name), Input.Value.to_string()));
			}

			if Input.Kind == ::GeneratorRegistry::Input_Kind::Digest {
				Digest_Inputs.push((format!("matrix gate {}", Row.Name), Input.Value.to_string()));
			}
		}
	}

	assert!(!Owner_Inputs.is_empty(), "validator/gate owner input declarations were not collected");

	let Owner_Names:Vec<&str> = ::GeneratorRegistry::Owners().iter().map(|Row| Row.Name).collect();

	let Unknown_Owners:Vec<String> = Owner_Inputs
		.iter()
		.filter(|(_, Owner)| !Owner_Names.contains(&Owner.as_str()))
		.map(|(Declared_By, Owner)| format!("{Declared_By}: {Owner}"))
		.collect();

	assert!(
		Unknown_Owners.is_empty(),

		"validator/gate owner inputs reference unknown owners: {Unknown_Owners:?}"
	);

	assert!(!Digest_Inputs.is_empty(), "validator/gate digest input declarations were not collected");

	let Invalid_Digests:Vec<String> = Digest_Inputs
		.iter()
		.filter(|(_, Digest)| {
			!Digest.starts_with("Target/Knowledge.redb#")

				|| Digest.split_once('#').map(|(_, Selector)| Selector.is_empty()).unwrap_or(true)
		})
		.map(|(Declared_By, Digest)| format!("{Declared_By}: {Digest}"))
		.collect();

	assert!(
		Invalid_Digests.is_empty(),

		"digest inputs must select rows in Target/Knowledge.redb#...: {Invalid_Digests:?}"
	);

	let Has_Duplicates = |IDs:&[&str]| {
		let mut Unique = IDs.to_vec();

		Unique.sort();

		Unique.dedup();

		Unique.len() != IDs.len()
	};

	assert!(!Owner_IDs.is_empty() && !Has_Duplicates(&Owner_IDs), "owner names contain duplicates");

	assert!(!Generator_IDs.is_empty() && !Has_Duplicates(&Generator_IDs), "generator ids contain duplicates");

	assert!(!Derivation_IDs.is_empty() && !Has_Duplicates(&Derivation_IDs), "derivation ids contain duplicates");

	assert!(!Artifact_IDs.is_empty() && !Has_Duplicates(&Artifact_IDs), "artifact ids contain duplicates");

	assert!(!Row_IDs.is_empty() && !Has_Duplicates(&Row_IDs), "verification matrix row ids contain duplicates");

	const Required_Declarations:&[(&str, &str)] = &[
		("owner Maintain", "Element/Maintain"),

		("owner Exchange", "Element/Exchange"),

		("owner Common", "Element/Common"),

		(
			"gate PerformanceBudgetCheck",

			"Element/Maintain/PerformanceDocumentation/Source",
		),

		(
			"gate PerformanceBudgetCheck",

			"Element/Maintain/PerformanceCore/Source",
		),

		(
			"matrix gate TemplateCheck",

			"Element/Maintain/TemplateCore/Source",
		),

		(
			"artifact Maintain.Template",

			"Element/Maintain/TemplateCore/Source",
		),

		(
			"matrix row ownership.artifact-producer",

			"Element/Maintain/Configuration/Source/Ownership/Contract.rs#Finding_Artifact_Without_Producer",
		),

		(
			"matrix row ownership.artifact-producer",

			"Element/Maintain/Configuration/Source/Ownership/Tests.rs",
		),

		(
			"matrix row ownership.artifact-producer",

			".config/land/generated/ownership/Ownership.toml",
		),
	];

	for &(Owner, Path) in Required_Declarations {
		assert!(
			Declared.iter().any(|(Each_Owner, Each_Path)| {
				Each_Owner.as_str() == Owner && Each_Path.as_str() == Path
			}),

			"required metadata declaration missing: {Owner}: {Path}"
		);
	}

	let mut Missing:Vec<String> = Vec::new();

	let mut Missing_Anchors:Vec<String> = Vec::new();

	let mut Invalid_Shapes:Vec<String> = Vec::new();

	let mut Retired_Hits:Vec<String> = Vec::new();

	for (Owner, Path) in &Declared {
		if !Path.is_empty()

			&& (Path.starts_with('/')
				|| Path.contains('\\')
				|| Path.starts_with("./")
				|| Path.starts_with("../")
				|| Path.contains("//"))

		{
			Invalid_Shapes.push(format!("{Owner}: {Path}"));
		}

		if Is_Retired(Path) {
			Retired_Hits.push(format!("{Owner}: {Path}"));
		}

		if Path.is_empty()

			|| Path.contains('*')

			|| Path.contains('<')

			|| Path.contains(' ')

			|| Path.starts_with("Target/")

			|| Path.contains("/Target/")

		{
			continue;
		}

		let Check_Path = Path.split('#').next().unwrap_or(Path.as_str());

		if !Root.join(Check_Path).exists() {
			Missing.push(format!("{Owner}: {Path}"));
		}

		if let Some((Base, Anchor)) = Path.split_once('#') {
			if Root.join(Base).is_file() {
				let Text = std::fs::read_to_string(Root.join(Base)).unwrap_or_default();

				if !Text.contains(Anchor) {
					Missing_Anchors.push(format!("{Owner}: {Path}"));
				}
			}
		}
	}

	assert!(
		Retired_Hits.is_empty(),

		"retired split paths remain in registry metadata: {Retired_Hits:?}"
	);

	assert!(
		Missing.is_empty(),

		"registry metadata paths do not exist: {Missing:?}"
	);

	assert!(
		Missing_Anchors.is_empty(),

		"registry metadata anchors are not found in their target files: {Missing_Anchors:?}"
	);

	assert!(
		Missing_Test_Names.is_empty(),

		"verification matrix test names are not found in their target files: {Missing_Test_Names:?}"
	);

	assert!(
		Invalid_Shapes.is_empty(),

		"metadata paths must be root-relative forward-slash paths: {Invalid_Shapes:?}"
	);
}

#[test]
fn cross_owner_prefixes_exist_cover_verification_leaves_and_reject_retired_split_roots() {

	const Required:&[&str] = &[
		"ValidateModel",

		"Dependency",

		"ServiceGraph",

		"CodegenDTO",

		"CodegenDTOModel",

		"CodegenTier",

		"CodegenTransport",

		"DeriveDTO",

		"DeriveTransport",

		"DeriveSkyChannel",

		"DeriveHandler",

		"FeatureCore",

		"Generator",

		"Boundary",

		"Manifest",

		"Scenario",

		"DecisionPolicy",

		"Grammar",

		"KnowledgeCore",

		"PerformanceDocumentation",

		"TemplateCore",

		"Manual",

		"Facts",

		"ToolsCore",

		"ConfigurationCore",

		"PerformanceCore",

		"Census",

		"CLIEliminate",

		"MaintainDeclaration",

		"DocumentationCore",

		"RunFallback",

		"RunVariable",

		"RunArgument",

		"RunSwitch",

		"RunError",

		"RunRender",

		"RunWorkbench",

		"RunMerge",

		"RunProfile",

		"LanguageAssociations",

		"AssetTables",

		"ContributionGraph",

		"VerificationMatrix",

		"FeatureMatrix",

		"WorkspaceTopology",

		"RunProfileModel",

		"RunResolve",

		"RunConfig",

		"RunLog",

		"RunWatcher",

		"BuildVariable",

		"BuildFallback",

		"BuildTarget",

		"BuildEnvironment",

		"BuildManifest",

		"BuildError",

		"BuildArgument",
	];

	const Required_Prefixes:&[&str] = &[
		"Element/Maintain/Configuration/Source/Registry.rs",

		"Element/Maintain/Configuration/Source/Registry",

		"Element/Maintain/GeneratorRegistry/Source/Library.rs",

		"Element/Maintain/GeneratorRegistry",

		"Element/Maintain/Configuration/Source/Ownership",

		"Element/Maintain/WorkspaceTopology",

		"Element/Maintain/Configuration/Source/Template",

		"Element/Maintain/Configuration/Source/Configuration",

		"Element/Maintain/Configuration/Source/Validate/Registry.rs",

		"Element/Maintain/Cargo.toml",

		"Cargo.toml",

		"Cargo.lock",

		".config/land",
	];

	let Root = Root();

	let Prefixes = LibraryMaintain::Validate::Incremental::Cross_Owner_Prefixes;

	assert!(!Prefixes.is_empty());

	for &Prefix in Prefixes {
		assert!(!Prefix.is_empty(), "cross-owner prefix is empty");

		assert!(
			!Prefix.starts_with('/')
				&& !Prefix.contains('\\')
				&& !Prefix.starts_with("./")
				&& !Prefix.starts_with("../")
				&& !Prefix.contains("//"),

			"cross-owner prefix must be a root-relative forward-slash path: {Prefix}"
		);
	}

	let mut Unique:Vec<&str> = Prefixes.to_vec();

	Unique.sort();

	Unique.dedup();

	assert_eq!(Unique.len(), Prefixes.len(), "cross-owner prefixes contain duplicates");

	let mut Missing:Vec<&str> = Vec::new();

	let mut Uncovered:Vec<&str> = Vec::new();

	let mut Retired_Hits:Vec<&str> = Vec::new();

	for &Prefix in Prefixes {
		if !Root.join(Prefix).exists() {
			Missing.push(Prefix);
		}

		if Prefix.contains("Configuration/Source/Build/Transaction/Mountain")

			|| Prefix.contains("Configuration/Source/Derive")

			|| Prefix.contains("Configuration/Source/Dependency")

			|| Prefix.contains("Configuration/Source/ServiceGraph")

			|| Prefix.contains("Configuration/Source/Template/Stage")

			|| Prefix.contains("Configuration/Source/Template/Render")

			|| Prefix.contains("Configuration/Source/Template/Model")

			|| Prefix.contains("Configuration/Source/Performance/")

			|| Prefix.contains("Configuration/Source/Manual/JSON")

			|| Prefix.contains("Configuration/Source/Manual/Lexeme")

			|| Prefix.contains("Configuration/Source/Manual/Model")

			|| Prefix.contains("Configuration/Source/Manual/Pages")

			|| Prefix.contains("Configuration/Source/Manual/Paths")

			|| Prefix.contains("Configuration/Source/Manual/Render")

			|| Prefix.contains("Configuration/Source/Manual/Text")

			|| Prefix.contains("Configuration/Source/Manual/Write")

			|| Prefix.contains("Configuration/Source/Facts")

			|| Prefix.contains("Configuration/Source/Configuration/")

			|| Prefix.contains("Configuration/Source/Census")

			|| Prefix.contains("Configuration/Source/Adapter")

			|| Prefix.contains("Configuration/Source/Assembly")

			|| Prefix.contains("Configuration/Source/Uses")

			|| Prefix.contains("Configuration/Source/Documentation/")

			|| Prefix.contains("Configuration/Source/Build/Contract/Argument/Variable")

			|| Prefix.contains("Configuration/Source/Build/Contract/Fallback")

			|| Prefix.contains("Configuration/Source/Build/Contract/Target")

			|| Prefix.contains("Configuration/Source/Build/Contract/Environment")

			|| Prefix.contains("Configuration/Source/Build/Contract/Manifest")

			|| Prefix.contains("Configuration/Source/Build/Contract/Error")

			|| Prefix.contains("Configuration/Source/Build/Contract/Argument")

			|| Prefix.contains("Configuration/Source/Run/Entry/Error")

			|| Prefix.contains("Configuration/Source/Run/Values/Environment/Render")

			|| Prefix.contains("Configuration/Source/Run/Values/Environment/Merge/Workbench")

			|| Prefix.contains("Configuration/Source/Run/Values/Environment/Merge/Filter")

			|| Prefix.contains("Configuration/Source/Run/Values/Environment/Merge/Validate")

			|| Prefix.contains("Configuration/Source/Run/Setup/Profile/Model")

			|| Prefix.contains("Configuration/Source/Run/Setup/Profile")

			|| Prefix.contains("Configuration/Source/LanguageAssociations/Model")

			|| Prefix.contains("Configuration/Source/LanguageAssociations/Compute")

			|| Prefix.contains("Configuration/Source/LanguageAssociations/Facts")

			|| Prefix.contains("Configuration/Source/AssetTables/Model")

			|| Prefix.contains("Configuration/Source/AssetTables/Compute")

			|| Prefix.contains("Configuration/Source/AssetTables/Facts")

			|| Prefix.contains("Configuration/Source/ContributionGraph/Model")

			|| Prefix.contains("Configuration/Source/ContributionGraph/Facts")

			|| Prefix.contains("Configuration/Source/VerificationMatrix/Model")

			|| Prefix.contains("Configuration/Source/VerificationMatrix/Render")

			|| Prefix.contains("Configuration/Source/VerificationMatrix/Evaluate")

			|| Prefix.contains("Configuration/Source/VerificationMatrix/Registry")

			|| Prefix.contains("Configuration/Source/FeatureMatrix/Contract")

			|| Prefix.contains("Configuration/Source/FeatureMatrix/Cargo")

			|| Prefix.contains("Configuration/Source/FeatureMatrix/Facts")

			|| Prefix.contains("Configuration/Source/Build/Resolution/WorkspaceTopology")

			|| Prefix.contains("Configuration/Source/Run/Setup/Config")

			|| Prefix.contains("Configuration/Source/Run/Lifecycle/Log")

			|| Prefix.contains("Configuration/Source/Watch")

			|| Prefix.contains("Configuration/Source/Run/Lifecycle/Process/Orchestrate/Launch/Watcher")

			|| Prefix.contains("Configuration/Source/Run/Values/Fallback")

			|| Prefix.contains("Configuration/Source/Run/Setup/Argument")

			|| Prefix.contains("Configuration/Source/Run/Values/Environment/Switch")

			|| Prefix.contains("Configuration/Source/CLI/Eliminate")

			|| Prefix.contains("Element/Maintain/Generator/Source/Registry")

		{
			Retired_Hits.push(Prefix);
		}
	}

	for &Crate in Required {
		if !Prefixes.iter().any(|Prefix| {
			Prefix.starts_with(&format!("Element/Maintain/{Crate}/"))
		}) {
			Uncovered.push(Crate);
		}
	}

	assert!(
		Missing.is_empty(),

		"cross-owner prefixes do not exist: {Missing:?}"
	);

	assert!(
		Retired_Hits.is_empty(),

		"retired split paths remain in cross-owner prefixes: {Retired_Hits:?}"
	);

	assert!(
		Uncovered.is_empty(),

		"verification-relevant leaf crates are not cross-owner prefixes: {Uncovered:?}"
	);

	let mut Missing_Required:Vec<&str> = Vec::new();

	for &Required in Required_Prefixes {
		if !Prefixes.contains(&Required) {
			Missing_Required.push(Required);
		}
	}

	assert!(
		Missing_Required.is_empty(),

		"required cross-owner metadata prefixes are missing: {Missing_Required:?}"
	);

	let Maintain = Root.join("Element/Maintain");

	let mut Uncovered_Leaves:Vec<String> = Vec::new();

	for Entry in std::fs::read_dir(&Maintain).expect("Maintain leaf directory") {
		let Entry = Entry.expect("Maintain leaf entry");

		let Crate_Path = Entry.path();

		if !Crate_Path.join("Cargo.toml").is_file() {
			continue;
		}

		let Source = Crate_Path.join("Source");

		if !Source.is_dir() {
			continue;
		}

		let Name = Entry.file_name().to_string_lossy().to_string();

		let mut Owns_Verification_Module = false;

		for Module in [
			"Report",

			"Options",

			"Cache",

			"Provenance",

			"Registry",

			"Validate",

			"Gate",

			"Incremental",

			"Template",

			"Manifest",

			"Policy",
		] {
			if Source.join(Module).exists() || Source.join(format!("{Module}.rs")).exists() {
				Owns_Verification_Module = true;

				break;
			}
		}

		if !Owns_Verification_Module {
			continue;
		}

		if !Prefixes.iter().any(|Prefix| Prefix.starts_with(&format!("Element/Maintain/{Name}/"))) {
			Uncovered_Leaves.push(Name);
		}
	}

	assert!(
		Uncovered_Leaves.is_empty(),

		"leaf crates owning verification/metadata modules are not cross-owner prefixes: {Uncovered_Leaves:?}"
	);

	let Manifest_Text = std::fs::read_to_string(Root.join("Cargo.toml")).expect("root Cargo.toml");

	let mut Unlisted:Vec<String> = Vec::new();

	for &Prefix in Prefixes {
		if let Some(Rest) = Prefix.strip_prefix("Element/Maintain/") {
			if let Some(Crate_Name) = Rest.strip_suffix("/Source") {
				if !Crate_Name.contains('/') {
					if !Root.join("Element/Maintain").join(Crate_Name).join("Cargo.toml").is_file()

						|| !Manifest_Text.contains(&format!("\"Element/Maintain/{Crate_Name}\""))

					{
						Unlisted.push(Crate_Name.to_string());
					}
				}
			}
		}
	}

	assert!(
		Unlisted.is_empty(),

		"cross-owner leaf crate prefixes lack workspace manifests/membership: {Unlisted:?}"
	);

	let Cross_Owner = LibraryMaintain::Validate::Incremental::Cross_Owner_Changed;

	for Path in [
		"Element/Maintain/Configuration/Source/Registry.rs",

		"Element/Maintain/GeneratorRegistry/Source/Library.rs",

		"Element/Maintain/ValidateModel/Source/Report.rs",

		"Element/Maintain/Dependency/Source/Drift.rs",

		"Element/Maintain/ServiceGraph/Source/Check.rs",

		"Element/Maintain/CodegenDTO/Source/Generator/DTO.rs",

		"Element/Maintain/DeriveDTO/Source/DTO.rs",

		"Element/Maintain/FeatureCore/Source/Registry.rs",

		"Element/Maintain/Generator/Source/Provenance.rs",

		"Element/Maintain/Boundary/Source/Check.rs",

		"Element/Maintain/Manifest/Source/Cargo.rs",

		"Element/Maintain/Scenario/Source/Cache.rs",

		"Element/Maintain/DecisionPolicy/Source/Gate.rs",

		"Element/Maintain/Grammar/Source/Template.rs",

		"Element/Maintain/KnowledgeCore/Source/Ask.rs",

		"Element/Maintain/TemplateCore/Source/Render.rs",

		"Element/Maintain/PerformanceDocumentation/Source/Library.rs",

		"Element/Maintain/Manual/Source/Pages.rs",

		"Element/Maintain/Facts/Source/Ensure.rs",

		"Element/Maintain/ToolsCore/Source/NLS.rs",

		"Element/Maintain/ConfigurationCore/Source/Binary/Sign/Windows.rs",

		"Element/Maintain/PerformanceCore/Source/Catalog.rs",

		"Element/Maintain/Census/Source/Walk.rs",

		"Element/Maintain/CLIEliminate/Source/Process/Run.rs",

		"Element/Maintain/MaintainDeclaration/Source/Assembly.rs",

		"Element/Maintain/DocumentationCore/Source/Policy.rs",

		"Element/Maintain/RunFallback/Source/Switch.rs",

		"Element/Maintain/RunVariable/Source/DirEnvironmentVariable.rs",

		"Element/Maintain/RunArgument/Source/Library.rs",

		"Element/Maintain/RunSwitch/Source/Apply.rs",

		"Element/Maintain/RunError/Source/Library.rs",

		"Element/Maintain/RunRender/Source/Format.rs",

		"Element/Maintain/RunWorkbench/Source/Names.rs",

		"Element/Maintain/RunMerge/Source/Validate.rs",

		"Element/Maintain/RunProfileModel/Source/Entry.rs",

		"Element/Maintain/RunConfig/Source/New.rs",

		"Element/Maintain/RunProfile/Source/Resolve/Load.rs",

		"Element/Maintain/LanguageAssociations/Source/Model.rs",

		"Element/Maintain/AssetTables/Source/Model.rs",

		"Element/Maintain/ContributionGraph/Source/Model.rs",

		"Element/Maintain/VerificationMatrix/Source/Model.rs",

		"Element/Maintain/FeatureMatrix/Source/Contract.rs",

		"Element/Maintain/WorkspaceTopology/Source/Model.rs",

		"Element/Maintain/RunResolve/Source/Library.rs",

		"Element/Maintain/RunLog/Source/Line/Start.rs",

		"Element/Maintain/RunWatcher/Source/Changed.rs",

		"Element/Maintain/BuildVariable/Source/Build/CompilerEnvironmentVariable.rs",

		"Element/Maintain/BuildFallback/Source/Name.rs",

		"Element/Maintain/BuildTarget/Source/Detect.rs",

		"Element/Maintain/BuildEnvironment/Source/Plist.rs",

		"Element/Maintain/BuildManifest/Source/Library.rs",

		"Element/Maintain/BuildError/Source/Library.rs",

		"Element/Maintain/BuildArgument/Source/Library.rs",

		"Element/Maintain/KnowledgeCore",

		"Element/Maintain/ValidateModel",

		"Cargo.toml",

		"Cargo.lock",

		".config/land/profiles.toml",
	] {
		assert!(
			Cross_Owner(&[String::from(Path)]),

			"cross-owner change not detected: {Path}"
		);
	}

	for Path in [
		"Element/Common/Source/A.ts",

		"Element/Maintain/CodegenEngine/Source/Engine/Contract.rs",

		"Element/Maintain/Configuration/Source/Validate/Check/Provenance.rs",

		"README.md",
	] {
		assert!(
			!Cross_Owner(&[String::from(Path)]),

			"unrelated change treated as cross-owner: {Path}"
		);
	}
}

#[test]
fn hand_defined_flags_new_table_and_stale_baseline() {

	use Check::Hand_Defined::Run;

	let Fixture = Scratch("hand-defined");

	Write_Fixture(
		&Fixture,

		"Element/Maintain/FeatureCore/Source/New_Table.rs",

		"pub const ROWS:&[(&str, &str)] = &[\n\t(\"a\", \"b\"),\n\t(\"c\", \"d\"),\n\t(\"e\", \"f\"),\n];\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Maintain/FeatureCore/Source/Registry.rs",

		"pub const ROWS:&[&str] = &[\"a\", \"b\", \"c\"];\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Grove/Configuration/Source/Host/Runtime/APIBridge/APIBridgeImpl/Methods/Registration/New_Table.rs",

		"pub const ROWS:&[(&str, &str)] = &[\n\t(\"a\", \"b\"),\n\t(\"c\", \"d\"),\n\t(\"e\", \"f\"),\n];\n",
	);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "hand-defined-table"
				&& Each.Detail.contains("New_Table.rs")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		!Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "hand-defined-table"
				&& Each.Detail.contains("Registry.rs")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "hand-defined-table"
				&& Each.Detail.contains("Methods/Registration/New_Table.rs")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Warn
				&& Each.Check == "stale-hand-defined-baseline"
		}),

		"{:?}",

		Outcome.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn shape_exhaustiveness_fails_closed_without_facts() {

	use Check::Shape_Exhaustiveness::Run;

	let Fixture = Scratch("shape-exhaustiveness");

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error && Each.Check == "derive"
		}),

		"{:?}",

		Outcome.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn store_seal_scratch_ratchet_flags_hand_rolled_patterns() {

	use Check::Store_Seal_Scratch::Run;

	let Fixture = Scratch("store-seal-scratch");

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Source/FieldLoop.rs",

		"pub fn Check(Fields:&[(&str, &str)]) -> Result<(), String> {\n\tfor (Field, Value) in Fields {\n\t\tif Field.is_empty() { return Err(Value.to_string()); }\n\t}\n\tOk(())\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Source/Compare.rs",

		"pub fn Check(Stored:&str, Computed:&str) -> bool {\n\tStored != Computed\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Source/Digest.rs",

		"pub fn Digest(Rows:&[&str]) -> String {\n\tModel::Digest_Of(&format!(\"{}\", Rows.len()))\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Source/Lookup.rs",

		"pub fn Lookup(Store:&std::path::Path, ID:&str) -> bool {\n\tS!(crate::Foundation::Family::Has_Row(Store, ID))\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Source/Foundation/Seal.rs",

		"pub fn Check(Stored:&str, Computed:&str) -> bool {\n\tStored != Computed\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Source/Documentation.rs",

		"//! The canonical code writes `for (Field, Value) in`, `!= Computed`,\n//! `Model::Digest_Of(&format!` and `S!(crate::Foundation::Family::Has_Row`.\npub fn Clean() -> bool { true }\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Test/Scratch.rs",

		"pub fn Dir() -> std::path::PathBuf {\n\tstd::env::temp_dir().join(\"probe\")\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Test/Support/Shared/Scratch.rs",

		"pub fn Dir() -> std::path::PathBuf {\n\tstd::env::temp_dir().join(\"probe\")\n}\n",
	);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	let Errors:Vec<&str> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| Each.Detail.as_str())
		.collect();

	for Name in [
		"Substrate/Store/Source/FieldLoop.rs",

		"Substrate/Store/Source/Compare.rs",

		"Substrate/Store/Source/Digest.rs",

		"Substrate/Store/Source/Lookup.rs",

		"Substrate/Store/Test/Scratch.rs",
	] {
		assert!(
			Errors.iter().any(|Detail| Detail.contains(Name)),

			"missing finding for {Name}: {Errors:?}"
		);
	}

	for Name in [
		"Substrate/Store/Source/Foundation/Seal.rs",

		"Substrate/Store/Source/Documentation.rs",

		"Substrate/Store/Test/Support/Shared/Scratch.rs",
	] {
		assert!(
			!Errors.iter().any(|Detail| Detail.contains(Name)),

			"unexpected finding for {Name}: {Errors:?}"
		);
	}

	let _ = std::fs::remove_dir_all(&Fixture);
}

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

#[test]
fn connective_match_arms_refuses_duplicate_and_accepts_declared_rows() {

	use Check::Connective_Match_Arms::Find_Duplicates;

	let Duplicates = Find_Duplicates(
		r#"
fn Route(k: &str) -> i32 {
    Compositional::Lookup! {
        Match: k,
        Rows: { "x" => 1, "y" => 2 },
        Fallback: 0,
    }
}

fn Hand(k: &str) -> i32 {
    match k {
        "x" => 1,
        "z" | "y" => 3,
        _ => 0,
    }
}
"#,
	)
	.expect("tokenize duplicate fixture");

	assert_eq!(Duplicates.len(), 2, "{Duplicates:?}");

	assert!(Duplicates.iter().any(|Each| Each.Literal == "x"));

	assert!(Duplicates.iter().any(|Each| Each.Literal == "y"));

	let Clean = Find_Duplicates(
		r#"
fn Route(k: &str) -> i32 {
    Compositional::Trigger! {
        Match: k,
        Rows: { "x" => 1, "y" if k.len() > 1 => 2 },
        Fallback: 0,
    }
}

fn Hand(k: &str) -> i32 {
    match k {
        "z" => 1,
        _ => 0,
    }
}
"#,
	)
	.expect("tokenize clean fixture");

	assert!(Clean.is_empty(), "{Clean:?}");

	let Doc_Only = Find_Duplicates(
		r#"
/// `"x" => 1` is only documentation.
fn Hand(k: &str) -> i32 {
    match k {
        "z" => 1,
        _ => 0,
    }
}
"#,
	)
	.expect("tokenize doc fixture");

	assert!(Doc_Only.is_empty(), "{Doc_Only:?}");
}

#[test]
fn connective_match_arms_run_scans_substrate_and_element_fixtures() {

	use Check::Connective_Match_Arms::Run;

	let Fixture = Scratch("connective-match-arms");

	let Duplicated = r#"
fn Route(k: &str) -> i32 {
    Compositional::Lookup! {
        Match: k,
        Rows: { "x" => 1, "y" => 2 },
        Fallback: 0,
    }
}

fn Hand(k: &str) -> i32 {
    match k {
        "x" => 1,
        _ => 0,
    }
}
"#;

	Write_Fixture(&Fixture, "Substrate/Probe/Source/Duplicate.rs", Duplicated);

	Write_Fixture(&Fixture, "Element/Probe/Source/Clean.rs", "fn Hand(k: &str) -> i32 {\n    match k {\n        \"z\" => 1,\n        _ => 0,\n    }\n}\n");

	Write_Fixture(&Fixture, "Substrate/Documentation/Duplicate.rs", Duplicated);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "match-arm-duplicate"
				&& Each.Detail.contains("Substrate/Probe/Source/Duplicate.rs")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		!Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& (Each.Detail.contains("Element/Probe/Source/Clean.rs")
					|| Each.Detail.contains("Documentation/Duplicate.rs"))
		}),

		"{:?}",

		Outcome.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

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

#[test]
fn store_terminal_defaults_checks_live_exit_lines() {

	use Check::Store_Terminal_Defaults::{Check_Rows, Run};

	let Fixture = Scratch("store-terminal-defaults");

	let Relative = "Element/Probe/Source/Exit.rs";

	Write_Fixture(
		&Fixture,

		Relative,

		"pub fn First() {\n\tstd::process::exit(1);\n}\n\npub fn Clean() -> usize {\n\t1\n}\n",
	);

	let Row = |ID:&str, Trigger:&str| Store::Lifecycle::Terminal::Type {
		ID:String::from(ID),

		Owner:String::from("Probe"),

		Kind:String::from("ExitCode"),

		Trigger:String::from(Trigger),

		Code:String::from("1"),

		Cleanup:vec![],

		Gate:String::from("cargo test -p Build"),
	};

	let Live = format!("{Relative}:2");

	let Valid = Check_Rows(&Fixture, &[Row("ProbeExit", &Live)]);

	assert!(Valid.is_empty(), "{Valid:?}");

	let Not_Exit = Check_Rows(&Fixture, &[Row("ProbeExit", &format!("{Relative}:6"))]);

	assert!(
		Not_Exit.iter().any(|Each| Each.contains("not exit-shaped")),

		"{Not_Exit:?}"
	);

	let Blank = Check_Rows(&Fixture, &[Row("ProbeExit", &format!("{Relative}:4"))]);

	assert!(Blank.iter().any(|Each| Each.contains("blank line")), "{Blank:?}");

	let Missing = Check_Rows(&Fixture, &[Row("ProbeExit", "Element/Probe/Source/Absent.rs:1")]);

	assert!(
		Missing.iter().any(|Each| Each.contains("does not resolve")),

		"{Missing:?}"
	);

	let Duplicate = Check_Rows(&Fixture, &[Row("ProbeExit", &Live), Row("ProbeExit", &Live)]);

	assert!(
		Duplicate.iter().any(|Each| Each.contains("duplicate terminal default id")),

		"{Duplicate:?}"
	);

	let Boundary = Check_Rows(&Fixture, &[Row("HardKillCocoon", &format!("{Relative}:6"))]);

	assert!(Boundary.is_empty(), "{Boundary:?}");

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error && Each.Check == "terminal-defaults"
		}),

		"{:?}",

		Outcome.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

#[test]
fn factory_shape_definition_checks_authored_parity() {

	use Check::Factory_Shape_Definition::Run;

	let Fixture = Scratch("factory-shape-definition");

	let Relative = "Substrate/Factory/Source/Definition.rs";

	let Real = std::fs::read_to_string(Root().join(Relative)).expect("read Definition.rs");

	Write_Fixture(&Fixture, Relative, &Real);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		..Options::ValidateModelOptionsRow::default()
	};

	let Good = Run(&Validate_Options);

	assert!(
		Good.Results.iter().all(|Each| Each.Level != Report::Level::Error),

		"{:?}",

		Good.Results
	);

	Write_Fixture(
		&Fixture,

		Relative,

		"L! {\n\tatom Bare = quote { #Input };\n\tshape Probe(Value) = quote { #Value };\n}\n",
	);

	let Bad = Run(&Validate_Options);

	assert!(
		Bad.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error && Each.Check == "shape-definition"
		}),

		"{:?}",

		Bad.Results
	);

	Write_Fixture(&Fixture, Relative, "L! {\n\tshape\n}\n");

	let Malformed = Run(&Validate_Options);

	assert!(
		Malformed.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error && Each.Check == "definition"
		}),

		"{:?}",

		Malformed.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

