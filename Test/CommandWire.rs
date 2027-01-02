//! # LibraryMaintain::Test::CommandWire: the typed command-wire derivation domain
//!
//! ## Contract
//!
//! - `Domain_Derives_Typed_Command_Wire_Tables_And_Certificate`: the
//!   `Maintain.CommandWire` domain derives both tables (`ReactorCommands` 12
//!   rows, `ReactorDomainCommands` 158 rows) from the canonical descriptor rows
//!   and the typed command enum declarations, passes every check, stamps a
//!   canonical `Land.Certificate/1` that verifies and is fresh, equals the
//!   committed certificate, encodes/decodes losslessly, reuses the memory memo
//!   and reports the committed Rust module and certificate fresh.
//! - `Render_Is_Deterministic_And_Validates_Wires`: the renderer is
//!   deterministic, emits the serde wire enums, const assertions and generated
//!   `wire()` dispatch, all invariants hold and `CommandWire::Gate::Check`
//!   accepts the committed artifacts.
//! - `Facts_Parse_Variants_Refuses_Undocumented_Variant`: a typed enum variant
//!   without a documented backticked wire is a refusal, never silently skipped.
//! - `MUST NOT` write the repository; no temp files are needed.
//!
//! ## Limits
//!
//! - Authored while builds were paused: these tests are not executed by the
//!   normal build (`autotests = false`; run `cargo test -p Maintain --test
//!   CommandWire` explicitly).
//! - The test pins row counts and sample joins; adding a command row requires
//!   updating the pinned counts here (and the generated certificate).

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

use std::path::{Path, PathBuf};

use LibraryMaintain::CommandWire;

fn Repo_Root() -> PathBuf { TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR")) }

/// The domain derives both typed tables, joins every descriptor row with its
/// typed command variant and stamps a canonical, fresh certificate.
#[test]
fn Domain_Derives_Typed_Command_Wire_Tables_And_Certificate() {
	let Root = Repo_Root();

	let Input = CommandWire::Derive::Input::New(Root.clone());

	let Machine = Hosted::Derivation::Machine::New();

	let First = Machine
		.Derive::<CommandWire::Derive::Domain>(&Input)
		.expect("derive CommandWire domain");

	assert_eq!(First.Cache, Hosted::Derivation::Cache::Computed);

	assert_eq!(First.Key, First.Input);

	assert!(First.Key.Is_Canonical());

	assert_eq!(First.Value.Schema, CommandWire::Model::Output_Schema);

	assert_eq!(First.Value.Tables.len(), 2);

	let File = &First.Value.Tables[0];

	let Domain = &First.Value.Tables[1];

	assert_eq!(File.Name, "ReactorCommands");

	assert_eq!(Domain.Name, "ReactorDomainCommands");

	assert_eq!(File.Row_Count, 12);

	assert_eq!(Domain.Row_Count, 158);

	assert_eq!(File.Rows.len(), 12);

	assert_eq!(Domain.Rows.len(), 158);

	assert!(
		First.Value.Problems.is_empty(),
		"command-wire problems: {:?}",
		First.Value.Problems
	);

	assert_eq!(
		First.Value.Checks.iter().filter(|Each| Each.Level == "pass").count(),
		7
	);

	assert_eq!(
		First.Value.Checks.iter().filter(|Each| Each.Level == "error").count(),
		0
	);

	for Table in &First.Value.Tables {
		assert!(
			Table.Rows.iter().all(|Row| {
				!Row.Variant.is_empty()
					&& !Row.Channel.is_empty()
					&& !Row.Wire.is_empty()
			}),
			"{} rows carry variant, channel and wire",
			Table.Name
		);

		for Pair in Table.Rows.windows(2) {
			assert!(
				Pair[0].Wire.as_str() < Pair[1].Wire.as_str(),
				"{} wires are strictly ascending: {} then {}",
				Table.Name,
				Pair[0].Wire,
				Pair[1].Wire
			);
		}
	}

	let Row = |Table: &CommandWire::Model::Table, Variant: &str| {
		Table.Rows.iter().find(|Each| Each.Variant == Variant).cloned()
	};

	let Read = Row(File, "ReadFile").expect("ReadFile row");

	assert_eq!(Read.Channel, "FileReadFile");

	assert_eq!(Read.Wire, "file:readFile");

	assert!(Read.Has_Fields);

	let Storage = Row(Domain, "StorageGet").expect("StorageGet row");

	assert_eq!(Storage.Channel, "StorageGet");

	assert_eq!(Storage.Wire, "storage:get");

	assert!(Storage.Has_Fields);

	let Configuration =
		Row(Domain, "ConfigurationUpdate").expect("ConfigurationUpdate row");

	assert_eq!(Configuration.Channel, "ConfigurationUpdate");

	assert_eq!(Configuration.Wire, "configuration:update");

	let SCM =
		Row(Domain, "SCMGetSourceControls").expect("SCMGetSourceControls row");

	assert_eq!(SCM.Channel, "SCMGetSourceControls");

	assert_eq!(SCM.Wire, "scm:getSourceControls");

	assert!(!SCM.Has_Fields);

	let Workspaces =
		Row(Domain, "WorkspacesAddFolder").expect("WorkspacesAddFolder row");

	assert_eq!(Workspaces.Channel, "WorkSpacesAddFolder");

	assert_eq!(Workspaces.Wire, "workspaces:addFolder");

	let Key = Machine
		.Key_Of::<CommandWire::Derive::Domain>(&Input)
		.expect("command-wire base key");

	let Engine_Text = Hosted::Certificate::JSON(&First.Certificate)
		.expect("engine certificate JSON");

	let Parsed = Hosted::Certificate::Parse(&Engine_Text)
		.expect("canonical command-wire certificate");

	assert_eq!(Parsed, First.Certificate);

	assert_eq!(Parsed.Domain, "Maintain.CommandWire");

	assert_eq!(Parsed.Generator, "Maintain CommandWire");

	assert_eq!(Parsed.Version, "command-wire/1");

	assert_eq!(Parsed.Policy, "CheckedIn");

	assert_eq!(Parsed.Key, Key);

	assert_eq!(Parsed.Input, Key);

	assert_eq!(Parsed.Inputs.len(), 7);

	assert_eq!(Parsed.Outputs.len(), 1);

	assert!(
		Hosted::Certificate::Verify(&Parsed).is_empty(),
		"command-wire certificate verifies: {:?}",
		Hosted::Certificate::Verify(&Parsed)
	);

	assert!(
		::Generator::Provenance::Digest::Certificate::Fresh_Certificate::Fn(&Parsed, &Root)
			.is_empty(),
		"command-wire certificate is fresh: {:?}",
		::Generator::Provenance::Digest::Certificate::Fresh_Certificate::Fn(&Parsed, &Root)
	);

	assert_eq!(
		std::fs::read_to_string(
			Root.join(CommandWire::Render::Certificate_Path),
		)
		.expect("committed command-wire certificate"),
		Engine_Text
	);

	assert_eq!(
		std::fs::read_to_string(Root.join(CommandWire::Render::Rust_Path))
			.expect("committed command-wire module"),
		CommandWire::Render::Rust(&First.Value)
	);

	let Encoded =
		<CommandWire::Derive::Domain as Hosted::Derivation::Domain>::Encode(
			&First.Value,
		)
		.expect("encode command-wire output");

	assert_eq!(
		<CommandWire::Derive::Domain as Hosted::Derivation::Domain>::Decode(
			&Encoded,
		)
		.expect("decode command-wire output"),
		First.Value
	);

	assert!(
		<CommandWire::Derive::Domain as Hosted::Derivation::Domain>::Decode(
			b"not json"
		)
		.is_none()
	);

	let Second = Machine
		.Derive::<CommandWire::Derive::Domain>(&Input)
		.expect("cached command-wire derive");

	assert_eq!(Second.Cache, Hosted::Derivation::Cache::Memory);

	assert_eq!(Second.Key, First.Key);

	let Rows = Machine
		.Check::<CommandWire::Derive::Domain>(&Input)
		.expect("check command-wire domain");

	let Stale: Vec<&Path> = Rows
		.iter()
		.filter(|Each| Each.Changed)
		.map(|Each| Each.Path.as_path())
		.collect();

	assert!(
		Stale.is_empty(),
		"generated command-wire outputs differ from a fresh derivation; run \
		 `Maintain CommandWire`: {Stale:?}"
	);
}

/// The renderer is deterministic, emits the serde wire enums, const assertions
/// and generated `wire()` dispatch, and every invariant holds.
#[test]
fn Render_Is_Deterministic_And_Validates_Wires() {
	let Root = Repo_Root();

	let Output = CommandWire::Compute::Fn(&Root).expect("compute command wire");

	let First = CommandWire::Render::Rust(&Output);

	let Second = CommandWire::Render::Rust(&Output);

	assert_eq!(First, Second);

	let Committed =
		std::fs::read_to_string(Root.join(CommandWire::Render::Rust_Path))
			.expect("committed command-wire module");

	assert_eq!(First, Committed);

	assert_eq!(
		CommandWire::Render::Declared_Counts(&Committed),
		Output.Tables.iter().map(|Each| Each.Row_Count).collect::<Vec<_>>(),
		"committed command-wire module declares the derived row counts"
	);

	assert!(
		CommandWire::Render::Drift(&Output, &Committed).is_ok(),
		"committed command-wire module matches the derived tables"
	);

	let Drifted = Committed.replacen(
		&format!(
			"pub const COUNT:usize = {}usize;",
			Output.Tables[1].Row_Count
		),
		&format!(
			"pub const COUNT:usize = {}usize;",
			Output.Tables[1].Row_Count + 1
		),
		1,
	);

	assert!(
		CommandWire::Render::Drift(&Output, &Drifted).is_err(),
		"a committed generated row-count drift must be refused"
	);

	for Needle in [
		"pub enum FileCommand {",
		"pub enum DomainCommand {",
		"#[serde(rename = \"file:readFile\")]",
		"#[serde(rename = \"configuration:update\")]",
		"pub const FILE_ROWS:&[(&str, &str, &str)] = &Build_File_Rows();",
		"pub const DOMAIN_ROWS:&[(&str, &str, &str)] = &Build_Domain_Rows();",
		"const FILE_WIRES:&[&str] = &[",
		"const DOMAIN_WIRES:&[&str] = &[",
		"const _: () = assert!(Valid(FILE_ROWS));",
		"const _: () = assert!(Valid(DOMAIN_ROWS));",
		"impl crate::IPC::CommandRuntime::Command::File::Enum {",
		"impl crate::IPC::CommandRuntime::Command::Domain::Enum {",
		"Self::ReadFile { .. } => FileCommand::ReadFile.As_Str(),",
		"Self::SCMGetSourceControls => DomainCommand::SCMGetSourceControls.As_Str(),",
		"Self::StorageGet { .. } => DomainCommand::StorageGet.As_Str(),",
	] {
		assert!(
			First.contains(Needle),
			"generated command-wire module lacks `{Needle}`"
		);
	}

	assert!(
		CommandWire::Render::Invariants(&Output).iter().all(|Each| Each.Ok),
		"command-wire invariants hold: {:?}",
		CommandWire::Render::Invariants(&Output)
	);

	CommandWire::Gate::Check(&Root)
		.expect("committed command-wire artifacts are fresh and valid");
}

/// A typed enum variant without a documented backticked wire is refused.
#[test]
fn Facts_Parse_Variants_Refuses_Undocumented_Variant() {
	assert!(
		CommandWire::Facts::Parse_Variants(
			"pub enum Enum { Undocumented }",
			"fixture",
		)
		.is_err(),
		"a variant without a documented wire must be refused"
	);

	let Parsed = CommandWire::Facts::Parse_Variants(
		"pub enum Enum {\n\t/// `x:y` - documented\n\tDocumented { field:String },\n\t/// `x:z` - unit\n\tUnit,\n}\n",

		"fixture",
	)
	.expect("documented variants parse");

	assert_eq!(Parsed.len(), 2);

	assert_eq!(Parsed[0].Name, "Documented");

	assert_eq!(Parsed[0].Wire, "x:y");

	assert!(Parsed[0].Has_Fields);

	assert_eq!(Parsed[1].Name, "Unit");

	assert_eq!(Parsed[1].Wire, "x:z");

	assert!(!Parsed[1].Has_Fields);
}
