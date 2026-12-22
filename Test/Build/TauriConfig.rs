//! # Test::TauriConfig: the generated TauriConfig mirrors the reflected fact
//!
//! ## Contract
//!
//! - `GeneratedTauriConfigMatchesTheFact`: every selected row of
//!   `Element/Rest/Generated/Fact/tauriConfig.json` appears in
//!   `Element/Mountain/Configuration/Source/Generated/TauriConfig.rs` with the
//!   same value and `Origin`.
//! - `MUST` skip with `NotEvaluated` when the fact is absent (a fresh checkout
//!   before `Rest Facts`), never fail on absence.
//!
//! ## Limits
//!
//! - Checks containment of the selected consts, not byte equality;
//!   `Eliminate::Emit::Write` formats the generated module.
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

use std::path::PathBuf;

/// The selected dotted key and the Rust const name emitted for it.
const Selected:&[(&str, &str)] = &[
	("identifier", "Identifier"),
	("productName", "ProductName"),
	("version", "Version"),
	("bundle.externalBin[0]", "ExternalBinNode"),
];

/// The generated module carries every selected fact row with its origin.
#[test]
fn GeneratedTauriConfigMatchesTheFact() {

	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");

	let FactAt = Root.join("Element/Rest/Generated/Fact/tauriConfig.json");

	let GenAt = Root
		.join("Element/Mountain/Configuration/Source/Generated/TauriConfig.rs");

	let Text = match std::fs::read_to_string(&FactAt) {
		Ok(Text) => Text,

		Err(_) => {
			println!("NotEvaluated: {} missing", FactAt.display());

			return;
		},
	};

	let Rows:Vec<Common::TauriConfig::Row::Row> =
		serde_json::from_str(&Text).expect("the fact parses");

	assert!(!Rows.is_empty(), "the fact carries rows");

	let Generated =
		std::fs::read_to_string(&GenAt).expect("the generated module exists");

	for (Key, Name) in Selected {
		let Row = Rows
			.iter()
			.find(|Each| Each.Key == *Key)
			.unwrap_or_else(|| panic!("{Key} missing from the fact"));

		assert_eq!(Row.Kind, "string", "{Key} is a string");

		let Decl = format!(
			"pub const {Name}:&str = {};",

			Hosted::Rust::Quote::Fn(&Row.Value)
		);

		assert!(
			Generated.contains(&Decl),

			"{Decl} missing from TauriConfig.rs"
		);

		assert!(
			Generated.contains(&Row.Origin),

			"origin for {Key} missing from TauriConfig.rs"
		);
	}
}
