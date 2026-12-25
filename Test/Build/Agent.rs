//! # Test::Agent: the generated AgentDirectories mirrors the reflected fact
//!
//! ## Contract
//!
//! - `GeneratedAgentDirectoriesMatchTheFact`: every row of
//!   `Element/Rest/Generated/Fact/promptLocations.json` appears in
//!   `Element/Mountain/Configuration/Generated/Rest/AgentDirectories.rs`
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

/// The generated module carries every fact row and the created agents.
#[test]
fn GeneratedAgentDirectoriesMatchTheFact() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");

	let FactAt = Root.join("Element/Rest/Generated/Fact/promptLocations.json");

	let GenAt = Root.join(
		"Element/Mountain/Configuration/Generated/Rest/AgentDirectories.rs",
	);

	let Text = match std::fs::read_to_string(&FactAt) {
		Ok(Text) => Text,

		Err(_) => {
			println!("NotEvaluated: {} missing", FactAt.display());

			return;
		},
	};

	let Rows:Vec<Common::Agent::Directory::Type::Row::Struct> =
		serde_json::from_str(&Text).expect("the fact parses");

	assert!(!Rows.is_empty(), "the fact carries rows");

	let Generated =
		std::fs::read_to_string(&GenAt).expect("the generated module exists");

	for Each in &Rows {
		let Path = Each.Path.strip_prefix("~/").unwrap_or(&Each.Path);

		let Literal = proc_macro2::Literal::string(Path);

		assert!(
			Generated.contains(&format!("Path: {Literal}")),
			"row {Path} missing from AgentDirectories.rs"
		);

		assert!(
			Generated.contains(&Each.Origin),
			"origin for {Path} missing from AgentDirectories.rs"
		);
	}

	let Created = |Path:&str| {
		let Literal = proc_macro2::Literal::string(Path);

		let Pattern = format!("Path: {Literal}");

		Generated.split("Row {").any(|Block| {
			Block.contains(&Pattern) && Block.contains("Create: true")
		})
	};

	assert!(
		Created(".claude/agents"),
		"the personal claude agents row is created"
	);

	assert!(
		Created(".copilot/agents"),
		"the personal copilot agents row is created"
	);
}

use std::path::PathBuf;
