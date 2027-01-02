//! # Derivation::SourceInventory::Test_Registry: canonical typed test registry and anchor queries
//!
//! ## Contract
//!
//! - `Rows(Snapshot)` / `Published(Root)`: the canonical typed test registry
//!   rows (`TestRow::Struct`: owning `Path`, `ModulePath`, `Name`, closed
//!   `TestKind`, `Line`, content `Digest`), derived from the SourceInventory
//!   facts or read back from the published redb `SourceInventory` test rows
//!   (`Store::Derived::SourceInventory::Tests`).
//! - `Reference(Test)` / `References` / `Unit_Anchors` / `Vitest_Anchors` /
//!   `Unit_Control_Anchors`: canonical `<Path>#<Name>` anchor strings grouped by
//!   `TestKind` (`TestFn`/`DeclareTest` unit tests, `VitestIt`/`VitestDescribe`
//!   vitest tests, `UnitControl` negative controls).
//! - `Resolve(Snapshot, Reference)`: resolves one `<Path>#<Name>` reference
//!   through the derived Snapshot test-family anchor query and returns the
//!   typed `Anchor::Struct` (fails closed on malformed, missing or ambiguous
//!   references).
//! - `Missing` / `Require`: typed validation of `<Path>#<Name>` anchor lists
//!   against the derived test rows (`Query::Test_Anchor_Errors` /
//!   `Require_Test_Anchors`).
//!
//! ## Limits
//!
//! - Metadata over derived test rows only: no scanning, regex or source text;
//!   registry rows still own which tests verify which validator/gate.

/// Canonical typed test registry rows for one derived snapshot.
pub fn Rows(Snapshot: &Snapshot::Struct) -> &[TestRow::Struct] {
	&Snapshot.Tests
}

/// Published redb test rows of one Land root through the SourceInventory kind.
pub fn Published(Root: &Path) -> Result<Vec<TestRow::Struct>, String> {
	Store::Derived::SourceInventory::Tests(&super::Store_Path(Root))
}

/// Canonical `<Path>#<Name>` anchor text of one test row.
pub fn Reference(Test: &TestRow::Struct) -> String {
	format!("{}#{}", Test.Path, Test.Name)
}

/// Every canonical `<Path>#<Name>` reference in snapshot order.
pub fn References(Snapshot: &Snapshot::Struct) -> Vec<String> {
	Rows(Snapshot).iter().map(Reference).collect()
}

/// Unit-test anchors (`#[test]` and declared-test macro rows).
pub fn Unit_Anchors(Snapshot: &Snapshot::Struct) -> Vec<String> {
	Of_Kinds(Snapshot, &[TestKind::Enum::TestFn, TestKind::Enum::DeclareTest])
}

/// Vitest anchors (`it`/`test` and `describe`/`suite` titles).
pub fn Vitest_Anchors(Snapshot: &Snapshot::Struct) -> Vec<String> {
	Of_Kinds(Snapshot, &[TestKind::Enum::VitestIt, TestKind::Enum::VitestDescribe])
}

/// Unit negative-control anchors.
pub fn Unit_Control_Anchors(Snapshot: &Snapshot::Struct) -> Vec<String> {
	Of_Kinds(Snapshot, &[TestKind::Enum::UnitControl])
}

fn Of_Kinds(Snapshot: &Snapshot::Struct, Kinds: &[TestKind::Enum]) -> Vec<String> {
	Rows(Snapshot)
		.iter()
		.filter(|Each| Kinds.contains(&Each.TestKind))
		.map(Reference)
		.collect()
}

/// Resolve one `<Path>#<Name>` reference to its typed derived test anchor.
pub fn Resolve(
	Snapshot: &Snapshot::Struct,

	Reference: &str,
) -> Result<Anchor::Struct, String> {
	let Some((Path, Symbol)) = Reference.split_once('#') else {
		return Err(format!(
			"test anchor `{Reference}` must be a `<Path>#<Symbol>` string"
		));
	};

	Snapshot.Test_Anchor(Path, Symbol)
}

/// Typed errors for every `<Path>#<Name>` reference that does not resolve to
/// exactly one derived test row.
pub fn Missing(Snapshot: &Snapshot::Struct, Anchors: &[&str]) -> Vec<String> {
	super::Query::Test_Anchor_Errors(Snapshot, Anchors)
}

/// Fail closed unless every `<Path>#<Name>` reference resolves to exactly one
/// derived test row.
pub fn Require(Snapshot: &Snapshot::Struct, Anchors: &[&str]) -> Result<(), String> {
	super::Query::Require_Test_Anchors(Snapshot, Anchors)
}

use std::path::Path;

use Common::Ontology::Migration::Inventory::{Anchor, Snapshot, TestKind, TestRow};
