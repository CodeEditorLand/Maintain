//! # LibraryMaintain::Test::GenerationEffect: the generation effect interpreter
//!
//! ## Contract
//!
//! - `Write_Effect_Writes_Through_Eliminate_And_Reports_Change`: applying a
//!   `Write` effect forms the text through `Eliminate::Emit::Form_Checked`,
//!   stamps the producer once, writes only when the bytes differ, and a second
//!   apply reports `Changed:false`.
//! - `Emit_Write_Builds_And_Applies_Write_Effect`: `Codegen::Emit::Write`
//!   builds the `Write` effect, reports the changed answer and honors a dry
//!   run.
//! - `Codegen_Generators_Share_One_Write_Stage`: every Codegen generator
//!   source writes and compares through `Codegen::Emit::Write`/`Emit::Apply`;
//!   the generator tree contains no `Table::Differs`, `Table::Write`,
//!   `Hosted::File::WriteChanged` or `WriteChangedBytes` call, and
//!   `std::fs::write` appears only in `Reverse.rs` for the authored
//!   `ReversePolicy.ts` section.
//! - `Write_Effect_Dry_Run_Compares_Without_Writing`: a dry-run `Write` reports
//!   whether the bytes differ without creating the file.
//! - `Write_Effect_Compares_Bytes_Exactly`: a passthrough extension writes and
//!   compares the exact bytes; a changed byte reports `Changed:true`.
//! - `Write_Effect_TypeScript_Validates_Through_Tsrs_Gate`: a `.ts` write
//!   refuses a tsrs type error on both the real and dry run without writing,
//!   and writes a valid script through the `Eliminate::Emit` gate.
//! - `Delete_Effect_Removes_File_And_Dry_Run_Keeps_It`: a dry-run `Delete`
//!   reports whether the file exists and keeps it; a real `Delete` removes it
//!   and a second delete reports `Changed:false`.
//! - `Record_Effect_Writes_Receipt_And_Dry_Run_Does_Not`: a dry-run `Record`
//!   returns the receipt without opening the store; a real `Record` writes one
//!   `Receipt` row; a record without a store is refused.
//! - `Watch_Effect_Records_Intent_Without_Writing`: `Watch` returns the watched
//!   path and never creates a file.
//! - `Artifact_Machine_Commit_Applies_Write_Then_Record`: the generic
//!   `Artifact::Machine` commit effect applies through the same interpreter,
//!   writing once and recording an unchanged receipt on the next run.
//! - `MUST` fail loudly on a wrong result; no silent skip (mechanism: `expect`
//!   / `expect_err`).
//!
//! ## Limits
//!
//! - Fixtures are scratch files under the process temp directory, removed when
//!   the test ends.
//! - The tests cover the Maintain stage; the Store interpreter's stage trait is
//!   the seam, so a second stage is not exercised here.
//! - The write-stage scan reads generator sources as text; it does not compile
//!   or evaluate them.
//!
//! Because: every generator effect executes through one interpreter, so a dry
//! run, a real run and a receipt are proven on the same path the CLI uses.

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

use std::path::PathBuf;

use LibraryMaintain::Codegen::Emit;
use Store::{
	Generation::{Artifact, Effect},
	Receipt,
};

/// A unique scratch directory for one test, removed when the value drops.
struct Scratch {
	/// The scratch root.
	Root:PathBuf,
}

impl Scratch {
	/// Create an empty scratch root.
	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir().join(format!(
			"land-generation-effect-{Name}-{}",
			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch directory");

		Self { Root }
	}

	/// One file path under the scratch root.
	fn At(&self, Name:&str) -> PathBuf { self.Root.join(Name) }

	/// The scratch store path (not created until a write).
	fn Store(&self) -> PathBuf { self.Root.join("Knowledge.redb") }
}

impl Drop for Scratch {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// A `Write` effect for `Bytes` at `At` under the `Test` producer.
fn Write_At(At:&std::path::Path, Bytes:&[u8]) -> Effect::Enum {
	Effect::Enum::Write {
		Path:At.display().to_string(),

		Bytes:Bytes.to_vec(),

		Producer:String::from("Test"),
	}
}

#[test]
fn Write_Effect_Writes_Through_Eliminate_And_Reports_Change() {
	let Scratch = Scratch::New("write");

	let At = Scratch.At("Out.rs");

	let Path = At.display().to_string();

	let Source = "fn f() { let X = 5; g(X); }\n";

	let Effect = Write_At(&At, Source.as_bytes());

	let First = Emit::Apply(&Effect, false, None).expect("write");

	assert_eq!(First.Effect, "Write");

	assert!(First.Changed, "the first write changes the file");

	assert_eq!(First.Path.as_deref(), Some(Path.as_str()));

	let Written = std::fs::read_to_string(&At).expect("read");

	assert!(Written.contains("g(5)"), "the binding was inlined: {Written}");

	assert!(!Written.contains("let X"), "the binding is gone: {Written}");

	assert!(Written.starts_with("// Generated by Test; do not edit.\n"));

	let Formed = Eliminate::Emit::Form_Checked(
		&At,
		Source,
		LibraryMaintain::TypeCheck::Counts,
		"Test",
	)
	.expect("form");

	assert_eq!(
		Written, Formed,
		"the write stage forms and stamps exactly once"
	);

	let Again = Emit::Apply(&Effect, false, None).expect("again");

	assert!(!Again.Changed, "the same bytes report unchanged");
}

#[test]
fn Emit_Write_Builds_And_Applies_Write_Effect() {
	let Scratch = Scratch::New("emit-write");

	let At = Scratch.At("Out.json");

	let First =
		Emit::Write(&At, "{\"A\":1}", "Test", false, None).expect("write");

	assert!(First.Changed);

	assert_eq!(First.Path, At);

	let Again =
		Emit::Write(&At, "{\"A\":1}", "Test", false, None).expect("again");

	assert!(!Again.Changed, "the same bytes report unchanged");

	let Dry = Emit::Write(&At, "{\"A\":2}", "Test", true, None).expect("dry");

	assert!(Dry.Changed, "the dry run sees different bytes");

	assert_eq!(
		std::fs::read_to_string(&At).expect("read"),
		"{\"A\":1}",
		"a dry run leaves the file unchanged"
	);
}

#[test]
fn Write_Effect_Dry_Run_Compares_Without_Writing() {
	let Scratch = Scratch::New("dry-write");

	let At = Scratch.At("Out.json");

	let Effect = Write_At(&At, b"{\"A\":1}");

	let Dry = Emit::Apply(&Effect, true, None).expect("dry");

	assert!(Dry.Changed, "the missing file differs");

	assert!(!At.exists(), "a dry run must not create the file");

	let Real = Emit::Apply(&Effect, false, None).expect("write");

	assert!(Real.Changed);

	let Again = Emit::Apply(&Effect, true, None).expect("dry again");

	assert!(!Again.Changed, "the bytes now match");

	let Empty = Scratch.At("Empty.json");

	assert!(
		Emit::Apply(&Write_At(&Empty, b""), true, None)
			.expect("dry empty")
			.Changed,
		"a missing empty file would still be created"
	);

	assert!(!Empty.exists(), "the empty dry run does not create the file");
}

#[test]
fn Write_Effect_Compares_Bytes_Exactly() {
	let Scratch = Scratch::New("bytes");

	let At = Scratch.At("Out.json");

	assert!(
		Emit::Apply(&Write_At(&At, b"{\"A\":1}"), false, None)
			.expect("first")
			.Changed
	);

	assert_eq!(std::fs::read(&At).expect("read"), b"{\"A\":1}".to_vec());

	assert!(
		!Emit::Apply(&Write_At(&At, b"{\"A\":1}"), false, None)
			.expect("same")
			.Changed,
		"identical bytes report unchanged"
	);

	assert!(
		Emit::Apply(&Write_At(&At, b"{\"A\":2}"), false, None)
			.expect("different")
			.Changed
	);

	assert_eq!(std::fs::read(&At).expect("read"), b"{\"A\":2}".to_vec());
}

#[test]
fn Write_Effect_TypeScript_Validates_Through_Tsrs_Gate() {
	let Scratch = Scratch::New("ts-gate");

	let Bad = Scratch.At("Bad.ts");

	let BadEffect =
		Write_At(&Bad, b"export const Value: number = \"not a number\";\n");

	let Error = Emit::Apply(&BadEffect, false, None)
		.expect_err("a type error is refused");

	assert!(
		Error.to_string().contains("tsrs type-check failed"),
		"the refusal names the tsrs gate: {Error}"
	);

	assert!(
		Error.to_string().contains("TS2322"),
		"the refusal carries the diagnostic code: {Error}"
	);

	assert!(!Bad.exists(), "a refused script is not written");

	let Dry = Emit::Apply(&BadEffect, true, None)
		.expect_err("a dry run validates too");

	assert!(
		Dry.to_string().contains("tsrs type-check failed"),
		"the dry refusal names the tsrs gate: {Dry}"
	);

	let Good = Scratch.At("Good.ts");

	let Outcome = Emit::Apply(
		&Write_At(&Good, b"export const Value: number = 1;\n"),
		false,
		None,
	)
	.expect("a valid script writes");

	assert!(Outcome.Changed);

	let Written = std::fs::read_to_string(&Good).expect("read");

	assert!(Written.starts_with("// Generated by Test; do not edit.\n"));

	assert!(Written.contains("export const Value: number = 1;"));
}

#[test]
fn Delete_Effect_Removes_File_And_Dry_Run_Keeps_It() {
	let Scratch = Scratch::New("delete");

	let At = Scratch.At("Out.txt");

	std::fs::write(&At, "x").expect("seed");

	let Effect = Effect::Enum::Delete { Path:At.display().to_string() };

	let Dry = Emit::Apply(&Effect, true, None).expect("dry delete");

	assert_eq!(Dry.Effect, "Delete");

	assert!(Dry.Changed, "the file exists");

	assert!(At.exists(), "a dry run must not delete the file");

	let Real = Emit::Apply(&Effect, false, None).expect("delete");

	assert!(Real.Changed);

	assert!(!At.exists(), "the real delete removes the file");

	let Again = Emit::Apply(&Effect, false, None).expect("delete again");

	assert!(!Again.Changed, "a missing file reports unchanged");
}

#[test]
fn Record_Effect_Writes_Receipt_And_Dry_Run_Does_Not() {
	let Scratch = Scratch::New("record");

	let Store = Scratch.Store();

	let Effect = Effect::Enum::Record {
		Receipt:String::from("Element/Out.ts:unchanged"),

		Produced_By:String::from("Test"),
	};

	let Dry = Emit::Apply(&Effect, true, Some(&Store)).expect("dry record");

	assert_eq!(Dry.Receipt.as_deref(), Some("Element/Out.ts:unchanged"));

	assert!(!Store.exists(), "a dry run must not open the receipt store");

	let Refused = Emit::Apply(&Effect, false, None)
		.expect_err("a real record needs a store");

	assert!(
		Refused.to_string().contains("needs a store"),
		"the refusal names the missing store: {Refused}"
	);

	let Real = Emit::Apply(&Effect, false, Some(&Store)).expect("record");

	assert_eq!(Real.Receipt.as_deref(), Some("Element/Out.ts:unchanged"));

	let Rows = Receipt::Read(&Store).expect("receipts");

	assert_eq!(Rows.len(), 1, "one receipt row is written");

	assert_eq!(Rows[0].Element, "Test");

	assert_eq!(Rows[0].ID, "Element/Out.ts:unchanged");

	assert_eq!(Rows[0].Rule, "generation:record");

	assert_eq!(Rows[0].Verdict, "recorded");
}

#[test]
fn Watch_Effect_Records_Intent_Without_Writing() {
	let Scratch = Scratch::New("watch");

	let At = Scratch.At("Watched.ts");

	let Path = At.display().to_string();

	let Effect = Effect::Enum::Watch { Path:Path.clone() };

	let Dry = Emit::Apply(&Effect, true, None).expect("dry watch");

	assert_eq!(Dry.Effect, "Watch");

	assert_eq!(Dry.Path.as_deref(), Some(Path.as_str()));

	assert!(!Dry.Changed);

	assert!(!At.exists());

	let Real = Emit::Apply(&Effect, false, None).expect("watch");

	assert_eq!(Real.Effect, "Watch");

	assert_eq!(Real.Path.as_deref(), Some(Path.as_str()));

	assert!(!At.exists(), "a watch intent must not create the file");
}

/// A minimal artifact kind that echoes its model into a comment.
struct Echo;

impl Artifact::Kind for Echo {
	type Input = String;

	type Plan = String;

	fn Plan(&self, Input:&String) -> Result<String, String> {
		Ok(Input.clone())
	}

	fn Model(&self, Plan:&String) -> Result<String, String> {
		Ok(format!("model:{Plan}"))
	}

	fn Render(
		&self,
		_Plan:&String,
		Model:&str,
		_Current:&str,
	) -> Result<String, String> {
		Ok(format!("// {Model}\n"))
	}

	fn Verify(&self, _Plan:&String, _Text:&str) -> Result<(), String> { Ok(()) }

	fn Target(&self, Plan:&String) -> String { Plan.clone() }

	fn Producer(&self) -> &'static str { "Echo" }
}

#[test]
fn Artifact_Machine_Commit_Applies_Write_Then_Record() {
	let Scratch = Scratch::New("machine");

	let At = Scratch.At("Out.txt");

	let Store = Scratch.Store();

	let Target = At.display().to_string();

	let mut Each = Artifact::Machine::New(Echo, "");

	Each.Plan(&Target).expect("plan");

	Each.Model().expect("model");

	Each.Render().expect("render");

	Each.Verify().expect("verify");

	let Intent = Each.Commit(false).expect("commit");

	let Outcome =
		Emit::Apply(&Intent, false, Some(&Store)).expect("apply write");

	assert!(Outcome.Changed, "the first run writes the artifact");

	Each.Verify_Write().expect("verified");

	let Current = std::fs::read_to_string(&At).expect("read");

	let mut Again = Artifact::Machine::New(Echo, &Current);

	Again.Plan(&Target).expect("plan");

	Again.Model().expect("model");

	Again.Render().expect("render");

	Again.Verify().expect("verify");

	assert!(!Again.Changed, "the second run renders the same text");

	let Intent = Again.Commit(false).expect("commit unchanged");

	let Outcome =
		Emit::Apply(&Intent, false, Some(&Store)).expect("apply record");

	assert!(Outcome.Receipt.is_some(), "an unchanged run records its receipt");

	let Rows = Receipt::Read(&Store).expect("receipts");

	assert_eq!(Rows.len(), 1);
}

/// Every Codegen generator routes writes and comparisons through one stage.
#[test]
fn Codegen_Generators_Share_One_Write_Stage() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("Configuration/Source/Codegen");

	let Generators = [
		"Contract.rs",
		"DTO.rs",
		"Identity.rs",
		"Product/Merge.rs",
		"Reverse.rs",
		"Services.rs",
		"SwallowRules.rs",
		"Sync/Run.rs",
		"Tier.rs",
		"Transport.rs",
	];

	for Name in Generators {
		let At = Root.join(Name);

		let Text = std::fs::read_to_string(&At)
			.unwrap_or_else(|Cause| panic!("{}: {Cause}", At.display()));

		assert!(
			Text.contains("Emit::Write") || Text.contains("Emit::Apply"),
			"{Name} does not write through Codegen::Emit"
		);
	}

	for Entry in walkdir::WalkDir::new(&Root) {
		let Entry = Entry.expect("walk Codegen sources");

		if !Entry.file_type().is_file() {
			continue;
		}

		let At = Entry.path();

		if At.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		let Name = At
			.strip_prefix(&Root)
			.expect("Codegen path")
			.to_string_lossy()
			.replace('\\', "/");

		// The interpreter and its stage are the one write path; every other
		// generator must call them instead of touching files itself.
		if Name == "Emit.rs" || Name == "Eliminated.rs" {
			continue;
		}

		let Text = std::fs::read_to_string(At)
			.unwrap_or_else(|Cause| panic!("{Name}: {Cause}"));

		for Forbidden in [
			"Table::Differs",
			"Table::Write",
			"Hosted::File::WriteChanged",
			"WriteChangedBytes",
		] {
			assert!(
				!Text.contains(Forbidden),
				"{Name} still calls {Forbidden}; use Codegen::Emit"
			);
		}

		if Name == "Reverse.rs" {
			assert_eq!(
				Text.matches("std::fs::write").count(),
				1,
				"Reverse writes only the authored ReversePolicy section directly"
			);
		} else {
			assert!(
				!Text.contains("std::fs::write"),
				"{Name} writes a file outside the Codegen::Emit stage"
			);
		}
	}
}
