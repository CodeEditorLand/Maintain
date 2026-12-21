//! # Maintain::Test::Knowledge::FixtureEnvironment: the store fixture's environment
//!
//! ## Contract
//!
//! - The checks live in `Maintain::Fixture::Environment` (also run by `Maintain
//!   Gate` as `FixtureEnvironment`); this target calls them one by one so a
//!   failure names the check.
//! - `Baseline`: fixture render twice is byte-identical and every ingested
//!   `Channel`/`Service` row's provenance resolves under the pinned Editor
//!   source.
//! - `Digests_Match`: every recorded `SourceSha256` equals the module file's
//!   SHA-256.
//! - `Poison_Store_Row`: a tampered channel row in a scratch copy changes the
//!   fixture text, and an empty channel id is refused by the store.
//! - `Poison_Source_Byte`: one appended byte changes the digest the environment
//!   compares.
//! - `No_Test_Fixtures`: no ingested `Channel` or `Service` row comes from a
//!   test path (`test`/`tests`/`__tests__` segment, `*.test.ts` name).
//! - `Poison_Table`: every row of `Environment::Poisons()` runs over a scratch
//!   copy; semantic poisons (`tamper-store-row`, `empty-channel-id`,
//!   `digest-mismatch`, `missing-module`, `line-past-end`, `test-path-row`,
//!   `duplicate-row`, `truncated-store`) are detected and cosmetic poisons
//!   (`append-comment`, `append-whitespace`) leave extracted facts unchanged.
//!
//! ## Limits
//!
//! - Reads the current store; a missing store reports `NotEvaluated`.
//! - Does not re-run ingestion; the store is the fixture source.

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

use Maintain::Fixture::Environment;

/// The store the fixture is generated from.
fn Store() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Target/Knowledge.redb")
}

/// The pinned Editor source root the modules are relative to.
fn Source() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src")
}

/// The fixture render is deterministic and its provenance resolves.
#[test]
fn Baseline() {
	if !Store().exists() {
		println!("NotEvaluated: store missing");

		return;
	}

	Environment::Baseline(&Store(), &Source()).expect("baseline");
}

/// Every recorded source digest equals the module file's SHA-256.
#[test]
fn Digests_Match() {
	if !Store().exists() {
		println!("NotEvaluated: store missing");

		return;
	}

	Environment::Digests_Match(&Store(), &Source()).expect("digests");
}

/// A tampered store row changes the fixture, and an empty id is refused.
#[test]
fn Poison_Store_Row() {
	if !Store().exists() {
		println!("NotEvaluated: store missing");

		return;
	}

	Environment::Poison_Store_Row(&Store()).expect("store poison");
}

/// One appended source byte changes the digest the environment compares.
#[test]
fn Poison_Source_Byte() {
	if !Store().exists() {
		println!("NotEvaluated: store missing");

		return;
	}

	Environment::Poison_Source_Byte(&Store(), &Source())
		.expect("source poison");
}

/// No ingested row comes from a test fixture path.
#[test]
fn No_Test_Fixtures() {
	if !Store().exists() {
		println!("NotEvaluated: store missing");

		return;
	}

	Environment::No_Test_Fixtures(&Store()).expect("no test fixtures");
}

/// Every poison row meets its expected outcome in its direction.
#[test]
fn Poison_Table() {
	if !Store().exists() {
		println!("NotEvaluated: store missing");

		return;
	}

	let Rows = Environment::Poison_Table(&Store(), &Source());

	assert!(!Rows.is_empty(), "the poison table has rows");

	let Semantic =
		Rows.iter().filter(|(_, Kind, _)| Kind == "semantic").count();

	let Cosmetic =
		Rows.iter().filter(|(_, Kind, _)| Kind == "cosmetic").count();

	assert!(Semantic > 0, "the table has semantic poisons");

	assert!(Cosmetic > 0, "the table has cosmetic poisons");

	for (Name, Kind, Passed) in &Rows {
		assert!(
			*Passed,
			"{Kind} poison `{Name}` did not meet its expected outcome"
		);
	}
}
