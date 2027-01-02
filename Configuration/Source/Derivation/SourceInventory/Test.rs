//! # Derivation::SourceInventory::Test: fixture and negative-control tests for the source-inventory owner
//!
//! ## Contract
//!
//! - Fixtures cover Rust inline/out-of-line/`#[path]` modules, declaration
//!   macros, duplicate TypeID suffixing, TypeScript interfaces/classes/enums/
//!   aliases and Vitest test calls.
//! - Negative controls cover Rust/TypeScript parse errors, missing module
//!   targets, unknown declaration macros, duplicate file keys, unresolved
//!   curated rows and stale published redb rows.
//! - The published-snapshot fixture uses a TestSupport scratch redb store and
//!   removes it before returning.
//!
//! ## Limits
//!
//! - Unit-level fixtures only; the full repository scan runs through `Maintain
//!   -- SourceInventory` in the authorized phase.

#[test]
fn RustInlineOutOfLineMacrosAndTestsParse() {
	let mut Known = bbtree::unsync::BBTreeSet::new();
	Known.insert(String::from("Element/Demo/Source/Library.rs"));
	Known.insert(String::from("Element/Demo/Source/Child.rs"));
	let Source = r#"
pub mod Child;

pub mod Inline {
	pub struct InlineType;

	#[test]
	fn Inlined_Test() {}
}

pub struct RootType;

pub enum RootEnum { A }

pub type RootAlias = RootType;

pub trait RootTrait {}

#[test]
fn Root_Test() {}

Carrier::Define_Container_Kind!(Kind, "Label", RootType, Columns = ["A"], Validate = Check);

Common::Define_Closed_Module!(ClosedFamily, Default = One, One, Two);

Carrier::Define_Closed_Enum!(State, Default = Off, Off, On);
"#;
	let Parsed = super::Rust::Parse(
		"Element/Demo/Source/Library.rs",
		"Demo",
		"",
		Carrier::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		Source,
		&Known,
	)
	.expect("rust fixture parses");

	assert!(Parsed.Modules.iter().any(|Each| Each.Name == "Child" && !Each.Inline && Each.Target.as_deref() == Some("Element/Demo/Source/Child.rs")));

	assert!(Parsed.Modules.iter().any(|Each| Each.Name == "Inline" && Each.Inline));

	assert!(Parsed.Modules.iter().any(|Each| Each.Name == "ClosedFamily" && Each.Inline));

	for Name in ["RootType", "RootEnum", "RootAlias", "RootTrait", "InlineType", "Kind", "Enum", "State"] {
		assert!(
			Parsed.Declarations.iter().any(|Each| Each.Name == Name),
			"missing declaration {Name}"
		);
	}

	assert!(Parsed.Tests.iter().any(|Each| Each.Name == "Root_Test"));

	assert!(Parsed.Tests.iter().any(|Each| Each.Name == "Inlined_Test" && Each.ModulePath == "Inline"));
}

#[test]
fn RustRefusesParseErrorsUnknownMacrosAndMissingTargets() {
	let Known = bbtree::unsync::BBTreeSet::new();

	let Origin = Carrier::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored;

	let Parse_Error = super::Rust::Parse("Element/Demo/Source/Broken.rs", "Demo", "Source::Broken", Origin, "pub struct {", &Known);

	assert!(Parse_Error.is_err(), "parse error must fail closed");

	let Unknown = super::Rust::Parse("Element/Demo/Source/Unknown.rs", "Demo", "Source::Unknown", Origin, "Define_Unknown!(Thing);", &Known);

	let Error = Unknown.expect_err("unknown declaration macro refused");

	assert!(Error.contains("unknown declaration macro"), "{Error}");

	let Missing = super::Rust::Parse("Element/Demo/Source/Missing.rs", "Demo", "", Origin, "pub mod Absent;", &Known);

	let Error = Missing.expect_err("missing module target refused");

	assert!(Error.contains("no target file"), "{Error}");
}

#[test]
fn TypeScriptDeclarationsAndVitestTestsParse() {
	let Source = r#"
export interface Shape { x: number; }

export class Widget {}

export enum Mode { A, B }

export type Alias = string;
"#;

	let Parsed = super::TypeScript::Parse(
		"Element/Demo/Source/Interface.ts",
		"Demo",
		"Source::Interface",
		Carrier::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		Source,
	)
	.expect("ts fixture parses");

	for (Name, Kind) in [
		("Shape", Carrier::Ontology::Migration::Entry::DeclarationKind::Enum::Interface),
		("Widget", Carrier::Ontology::Migration::Entry::DeclarationKind::Enum::Class),
		("Mode", Carrier::Ontology::Migration::Entry::DeclarationKind::Enum::Enum),
		("Alias", Carrier::Ontology::Migration::Entry::DeclarationKind::Enum::Alias),
	] {
		assert!(
			Parsed.Declarations.iter().any(|Each| Each.Name == Name && Each.Declaration == Kind && Each.Digest.len() == 64 && Each.Line > 0),
			"missing TS declaration {Name}"
		);
	}

	let Test_Source = r#"
describe("Suite", () => {
	it("works", () => { expect(1).toBe(1); });
});
"#;

	let Tests = super::TypeScript::Parse(
		"Element/Demo/Test/Widget.test.ts",
		"Demo",
		"Test::Widget.test",
		Carrier::Ontology::Migration::Entry::DeclarationOrigin::Enum::Test,
		Test_Source,
	)
	.expect("ts test fixture parses");

	assert!(Tests.Tests.iter().any(|Each| Each.Name == "Suite" && Each.TestKind == Carrier::Ontology::Migration::Inventory::TestKind::Enum::VitestDescribe));

	assert!(Tests.Tests.iter().any(|Each| Each.Name == "works" && Each.TestKind == Carrier::Ontology::Migration::Inventory::TestKind::Enum::VitestIt));
}

#[test]
fn TypeScriptRefusesParseErrors() {
	let Parsed = super::TypeScript::Parse(
		"Element/Demo/Source/Broken.ts",
		"Demo",
		"Source::Broken",
		Carrier::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		"export interface {",
	);

	assert!(Parsed.is_err(), "ts parse error must fail closed");
}

#[test]
fn FinalizeAssignsDeterministicDuplicateTypeIDsAndRefusesDuplicateFiles() {
	let Files = vec![File_Row("Element/Demo/Source/A.rs"), File_Row("Element/Demo/Source/B.rs")];

	let Declarations = vec![
		Declaration_Row("Element/Demo/Source/A.rs", "Thing", 1),
		Declaration_Row("Element/Demo/Source/B.rs", "Thing", 2),
	];

	let Snapshot = super::Finalize::Snapshot(Files, Vec::new(), Declarations, Vec::new()).expect("finalized");

	assert!(Snapshot.Declarations.iter().any(|Each| Each.TypeID == "Demo::Thing"));

	assert!(Snapshot.Declarations.iter().any(|Each| Each.TypeID == "Demo::Thing#2"));

	let Duplicate_Files = vec![File_Row("Element/Demo/Source/A.rs"), File_Row("Element/Demo/Source/A.rs")];

	let Error = super::Finalize::Snapshot(Duplicate_Files, Vec::new(), Vec::new(), Vec::new()).expect_err("duplicate file key refused");

	assert!(Error.contains("declared twice"), "{Error}");
}

#[test]
fn UnresolvedCuratedRowsAreRefused() {
	let Snapshot = Carrier::Ontology::Migration::Inventory::Snapshot::Struct::New();

	let Entry = Carrier::Ontology::Migration::CuratedEntry::Struct {
		ID: "Demo::Source::Missing",
		CanonicalName: "Missing",
		NewPath: None,
		Classification: "CoreContainer",
		Dependencies: &[],
		Fields: &[],
	};

	let Error = Carrier::Ontology::Migration::Inventory::Resolve::Fn(&[Entry], &Snapshot).expect_err("unresolved curated row refused");

	assert!(Error.contains("no current declaration"), "{Error}");
}

#[test]
fn PublishedSnapshotRoundTripsAndStalePublicationIsRefused() {
	let Root = TestSupport::Scratch::Dir::Fn("land-source-inventory", "store");

	let Store_Path = Root.join("Knowledge.redb");

	let Snapshot = Sample_Snapshot();

	Snapshot.Validate().expect("sample snapshot valid");

	let Count = Store::Derived::SourceInventory::Publish(&Store_Path, &Snapshot).expect("publishes");

	assert_eq!(Count, 4);

	let Read = Store::Derived::SourceInventory::Read(&Store_Path).expect("reads");

	assert_eq!(Read, Snapshot);

	assert_eq!(Store::Derived::SourceInventory::Files(&Store_Path).expect("files").len(), 1);

	assert_eq!(Store::Derived::SourceInventory::Modules(&Store_Path).expect("modules").len(), 1);

	assert_eq!(Store::Derived::SourceInventory::Declarations(&Store_Path).expect("declarations").len(), 1);

	assert_eq!(Store::Derived::SourceInventory::Tests(&Store_Path).expect("tests").len(), 1);

	Store::Derived::SourceInventory::Check(&Store_Path, &Snapshot).expect("published snapshot current");

	let mut Changed = Snapshot.clone();

	Changed.Files[0].Digest = Digest("changed");

	let Error = Store::Derived::SourceInventory::Check(&Store_Path, &Changed).expect_err("stale snapshot refused");

	assert!(Error.contains("stale") || Error.contains("differ"), "{Error}");

	TestSupport::Scratch::Clean::Fn(&Root);
}

fn Digest(Value: &str) -> String { Hosted::Digest::Bytes::Fn(Value.as_bytes()) }

fn File_Row(Path: &str) -> Carrier::Ontology::Migration::Inventory::FileRow::Struct {
	Carrier::Ontology::Migration::Inventory::FileRow::Struct {
		Path: Path.to_string(),
		Crate: String::from("Demo"),
		ModulePath: String::from(""),
		Language: Carrier::Ontology::Migration::Inventory::Language::Enum::Rust,
		Origin: Carrier::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		Digest: Digest(Path),
		Bytes: 1,
	}
}

fn Declaration_Row(Path: &str, Name: &str, Line: u64) -> Carrier::Ontology::Migration::Inventory::DeclarationRow::Struct {
	Carrier::Ontology::Migration::Inventory::DeclarationRow::Struct {
		TypeID: format!("Demo::{Name}"),
		Name: Name.to_string(),
		Crate: String::from("Demo"),
		Module: String::from(""),
		Path: Path.to_string(),
		Declaration: Carrier::Ontology::Migration::Entry::DeclarationKind::Enum::Struct,
		Origin: Carrier::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		Language: Carrier::Ontology::Migration::Inventory::Language::Enum::Rust,
		Digest: Digest(&format!("{Path}:{Line}")),
		Line,
	}
}

fn Sample_Snapshot() -> Carrier::Ontology::Migration::Inventory::Snapshot::Struct {
	let Path = "Element/Demo/Source/Library.rs";

	Carrier::Ontology::Migration::Inventory::Snapshot::Struct {
		Files: vec![File_Row(Path)],
		Modules: vec![Carrier::Ontology::Migration::Inventory::ModuleRow::Struct {
			Path: Path.to_string(),
			ParentModule: String::from(""),
			Name: String::from("Inline"),
			ModulePath: String::from("Inline"),
			Inline: true,
			Target: None,
			Origin: Carrier::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
			Line: 1,
		}],
		Declarations: vec![Declaration_Row(Path, "Thing", 2)],
		Tests: vec![Carrier::Ontology::Migration::Inventory::TestRow::Struct {
			Path: Path.to_string(),
			ModulePath: String::from("Inline"),
			Name: String::from("Works"),
			TestKind: Carrier::Ontology::Migration::Inventory::TestKind::Enum::TestFn,
			Line: 3,
			Digest: Digest("Works"),
		}],
	}
}
