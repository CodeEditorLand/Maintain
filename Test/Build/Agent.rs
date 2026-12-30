//! # Test::Agent: the generated AgentDirectories mirrors the reflected fact
//!
//! ## Contract
//!
//! - `GeneratedAgentDirectoriesMatchTheFact`: every row of the typed
//!   `Store::Upstream::PromptLocation` rows of `Target/Knowledge.redb` appear
//!   in `Element/Mountain/Configuration/Generated/Rest/AgentDirectories.rs`
//!   (home-relative `Path` and its `Origin`), and the two personal agent
//!   directories are `Create:true`.
//! - `MUST` skip with `NotEvaluated` when the fact is absent (a fresh checkout
//!   before `Rest Facts`), never fail on absence.
//!
//! ## Limits
//!
//! - Checks containment, not byte equality; `Eliminate::Stage::Emit::Write`
//!   formats the generated module, so the assertion is on row fields.
//!
//! Because: the Mountain build regenerates the module from the fact; this test
//! pins that the stored projection still reflects the current fact.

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

/// Decode the compact generated AgentDirectories rows back into owned tuples.
fn Decode_Rows(Text:&str) -> Vec<(String, bool, String, String, String)> {
	let Between = |Start:&str, End:&str| -> String {
		let From = Text.find(Start).expect("start marker") + Start.len();

		let Rest = &Text[From..];

		let To = Rest.find(End).expect("end marker");

		Rest[..To].to_string()
	};

	let Strings:Vec<String> = Between(
		"const STRINGS: &[&str] = &[",
		"];",
	)
	.lines()
	.map(str::trim)
	.filter(|Line| !Line.is_empty())
	.map(|Line| {
		serde_json::from_str::<String>(Line.trim_end_matches(','))
			.expect("pool string")
	})
	.collect();

	let Column = |Name:&str| -> Vec<usize> {
		let Marker = format!("const {Name}: &[");

		let From = Text.find(&Marker).expect("column marker") + Marker.len();

		let Rest = &Text[From..];

		let Body = Rest
			.split_once("= &[")
			.map(|(_, Each)| Each)
			.expect("column body");

		let To = Body.find("];").expect("column end");

		Body[..To]
			.split(|Character:char| !Character.is_ascii_digit())
			.filter(|Part| !Part.is_empty())
			.map(|Part| Part.parse::<usize>().expect("column index"))
			.collect()
	};

	let Path = Column("ROW_PATH");

	let Benign = Column("ROW_BENIGN");

	let Toggle = Column("ROW_TOGGLE");

	let Origin = Column("ROW_ORIGIN");

	let Create:Vec<bool> = Between("const ROW_CREATE: &[bool] = &[", "];")
		.split(|Character:char| !Character.is_ascii_alphabetic())
		.filter(|Part| *Part == "true" || *Part == "false")
		.map(|Part| Part == "true")
		.collect();

	Path.iter()
		.enumerate()
		.map(|(Index, Path)| {
			(
				Strings[*Path].clone(),
				Create[Index],
				Strings[Benign[Index]].clone(),
				Strings[Toggle[Index]].clone(),
				Strings[Origin[Index]].clone(),
			)
		})
		.collect()
}

/// The generated module carries every fact row and the created agents.
#[test]
fn GeneratedAgentDirectoriesMatchTheFact() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");

	let FactAt = Root.join("Target/Knowledge.redb");

	let GenAt = Root.join(
		"Element/Mountain/Configuration/Generated/Rest/AgentDirectories.rs",
	);

	let Rows = match Store::Upstream::PromptLocation::Read(&FactAt) {
		Ok(Rows) => Rows,

		Err(Why) => {
			println!("NotEvaluated: {} unreadable ({Why})", FactAt.display());

			return;
		},
	};

	assert!(!Rows.is_empty(), "the fact carries rows");

	let Generated =
		std::fs::read_to_string(&GenAt).expect("the generated module exists");

	let Decoded = Decode_Rows(&Generated);

	for Each in &Rows {
		let Path = Each.Path.strip_prefix("~/").unwrap_or(&Each.Path);

		assert!(
			Decoded.iter().any(|Row| Row.0 == Path && Row.4 == Each.Origin),
			"row {Path} missing from AgentDirectories.rs"
		);
	}

	let Created = |Path:&str| {
		Decoded.iter().any(|Row| Row.0 == Path && Row.1)
	};

	assert!(
		Created(".claude/agents"),
		"the personal claude agents row is created"
	);

	assert!(
		Created(".copilot/agents"),
		"the personal copilot agents row is created"
	);

	assert!(Generated.contains("const fn Build_Rows() -> [Row; "));

	assert!(Generated.contains("pub const Rows: &[Row] = &Build_Rows();"));

	assert!(!Generated.contains("Path: \".claude/agents\","));
}

use std::path::PathBuf;
