//! # Derivation::SourceInventory::Test: fixture and negative-control tests for the source-inventory owner
//!
//! ## Contract
//!
//! - Fixtures cover Rust inline/out-of-line/`#[path]` modules, declaration
//!   macros, duplicate TypeID suffixing, item declarations, imports/exports,
//!   TypeScript interfaces/classes/enums/aliases/functions, imports/exports and
//!   Vitest test calls, plus Cargo feature/target facts, the incremental parse
//!   cache and typed presence/anchor/module queries.
//! - Negative controls cover Rust/TypeScript parse errors, missing module
//!   targets, unknown declaration macros, duplicate file keys, duplicate item
//!   TypeIDs, missing file/crate references, bad digests, unresolved/ambiguous
//!   anchors, cache stale-digest refusal, unresolved curated rows and stale
//!   published redb rows.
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

Common::Define_Container_Kind!(Kind, "Label", RootType, Columns = ["A"], Validate = Check);

Common::Notice::Define_Closed_Module!(ClosedFamily, Default = One, One, Two);

Common::Notice::Define_Closed_Enum!(State, Default = Off, Off, On);
"#;
	let Parsed = super::Rust::Parse(
		"Element/Demo/Source/Library.rs",
		"Demo",
		"",
		Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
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

	let Origin = Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored;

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
		Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		Source,
	)
	.expect("ts fixture parses");

	for (Name, Kind) in [
		("Shape", Common::Ontology::Migration::Entry::DeclarationKind::Enum::Interface),
		("Widget", Common::Ontology::Migration::Entry::DeclarationKind::Enum::Class),
		("Mode", Common::Ontology::Migration::Entry::DeclarationKind::Enum::Enum),
		("Alias", Common::Ontology::Migration::Entry::DeclarationKind::Enum::Alias),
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
		Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Test,
		Test_Source,
	)
	.expect("ts test fixture parses");

	assert!(Tests.Tests.iter().any(|Each| Each.Name == "Suite" && Each.TestKind == Common::Ontology::Migration::Inventory::TestKind::Enum::VitestDescribe));

	assert!(Tests.Tests.iter().any(|Each| Each.Name == "works" && Each.TestKind == Common::Ontology::Migration::Inventory::TestKind::Enum::VitestIt));
}

#[test]
fn TypeScriptRefusesParseErrors() {
	let Parsed = super::TypeScript::Parse(
		"Element/Demo/Source/Broken.ts",
		"Demo",
		"Source::Broken",
		Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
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
	let Snapshot = Common::Ontology::Migration::Inventory::Snapshot::Struct::New();

	let Entry = Common::Ontology::Migration::CuratedEntry::Struct {
		ID: "Demo::Source::Missing",
		CanonicalName: "Missing",
		NewPath: None,
		Classification: "CoreContainer",
		Dependencies: &[],
		Fields: &[],
	};

	let Error = Common::Ontology::Migration::Inventory::Resolve::Fn(&[Entry], &Snapshot).expect_err("unresolved curated row refused");

	assert!(Error.contains("no current declaration"), "{Error}");
}

#[test]
fn PublishedSnapshotRoundTripsAndStalePublicationIsRefused() {
	let Root = TestSupport::Scratch::Dir::Fn("land-source-inventory", "store");

	let Store_Path = Root.join("Knowledge.redb");

	let Snapshot = Sample_Snapshot();

	Snapshot.Validate().expect("sample snapshot valid");

	let Count = Store::Derived::SourceInventory::Publish(&Store_Path, &Snapshot).expect("publishes");

	assert_eq!(Count, 11);

	let Read = Store::Derived::SourceInventory::Read(&Store_Path).expect("reads");

	assert_eq!(Read, Snapshot);

	assert_eq!(Store::Derived::SourceInventory::Files(&Store_Path).expect("files").len(), 1);

	assert_eq!(Store::Derived::SourceInventory::Modules(&Store_Path).expect("modules").len(), 1);

	assert_eq!(Store::Derived::SourceInventory::Declarations(&Store_Path).expect("declarations").len(), 1);

	assert_eq!(Store::Derived::SourceInventory::Tests(&Store_Path).expect("tests").len(), 1);

	assert_eq!(Store::Derived::SourceInventory::Items(&Store_Path).expect("items").len(), 1);

	assert_eq!(Store::Derived::SourceInventory::Imports(&Store_Path).expect("imports").len(), 1);

	assert_eq!(Store::Derived::SourceInventory::Exports(&Store_Path).expect("exports").len(), 1);

	assert_eq!(Store::Derived::SourceInventory::Crates(&Store_Path).expect("crates").len(), 1);

	assert_eq!(Store::Derived::SourceInventory::Features(&Store_Path).expect("features").len(), 1);

	assert_eq!(Store::Derived::SourceInventory::Targets(&Store_Path).expect("targets").len(), 1);

	assert_eq!(Store::Derived::SourceInventory::Facts(&Store_Path).expect("facts").len(), 1);

	assert_eq!(Snapshot.Signatures().len(), 1);

	assert_eq!(Snapshot.Signature("Demo::Helper").expect("signature view").Family, Common::Ontology::Migration::Inventory::FactFamily::Enum::FunctionSignature);

	Store::Derived::SourceInventory::Check(&Store_Path, &Snapshot).expect("published snapshot current");

	let mut Changed = Snapshot.clone();

	Changed.Files[0].Digest = Digest("changed");

	let Error = Store::Derived::SourceInventory::Check(&Store_Path, &Changed).expect_err("stale snapshot refused");

	assert!(Error.contains("stale") || Error.contains("differ"), "{Error}");

	let mut Changed_Feature = Snapshot.clone();

	Changed_Feature.Features[0].Default = false;

	Store::Derived::SourceInventory::Check(&Store_Path, &Changed_Feature).expect_err("stale feature family refused");

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn RustItemsImportsExportsAndAnchorsParse() {
	let mut Known = bbtree::unsync::BBTreeSet::new();
	Known.insert(String::from("Element/Demo/Source/Library.rs"));
	Known.insert(String::from("Element/Demo/Source/Elsewhere.rs"));
	let Source = r#"
use Common::Thing::{Alpha, Beta as Gamma};
pub use Common::Thing::Exported;

extern crate External as Ext;

pub const LIMIT: usize = 1;

pub static STATE: u8 = 2;

pub fn Helper() {}

#[path = "Elsewhere.rs"]
pub mod Moved;

pub struct RootType;

#[test]
fn Root_Test() {}
"#;
	let Library = "Element/Demo/Source/Library.rs";
	let Parsed = super::Rust::Parse(
		Library,
		"Demo",
		"",
		Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		Source,
		&Known,
	)
	.expect("rust fixture parses");

	assert!(Parsed.Items.iter().any(|Each| Each.Name == "Helper" && Each.Item == Common::Ontology::Migration::Inventory::ItemKind::Enum::Function));

	assert!(Parsed.Items.iter().any(|Each| Each.Name == "LIMIT" && Each.Item == Common::Ontology::Migration::Inventory::ItemKind::Enum::Const));

	assert!(Parsed.Items.iter().any(|Each| Each.Name == "STATE" && Each.Item == Common::Ontology::Migration::Inventory::ItemKind::Enum::Static));

	assert!(!Parsed.Items.iter().any(|Each| Each.Name == "Root_Test"), "test fns are test rows, not items");

	assert!(Parsed.Imports.iter().any(|Each| Each.Name == "Alpha" && Each.Source == "Common::Thing::Alpha"));

	assert!(Parsed.Imports.iter().any(|Each| Each.Name == "Gamma" && Each.Source == "Common::Thing::Beta"));

	assert!(Parsed.Imports.iter().any(|Each| Each.Name == "Ext" && Each.Source == "External"));

	assert!(Parsed.Exports.iter().any(|Each| Each.Name == "Exported" && Each.Source == "Common::Thing::Exported"));

	assert_eq!(Parsed.Exports.len(), 1);

	let Snapshot = super::Finalize::Assemble(super::Finalize::Parts {
		Files: vec![
			File_Row(Library),
			File_Row("Element/Demo/Source/Elsewhere.rs"),
		],
		Modules: Parsed.Modules,
		Declarations: Parsed.Declarations,
		Tests: Parsed.Tests,
		Items: Parsed.Items,
		Imports: Parsed.Imports,
		Exports: Parsed.Exports,
		Facts: Parsed.Facts,
		..super::Finalize::Parts::default()
	})
	.expect("assembled snapshot valid");

	assert!(Snapshot.Signature("Demo::Helper").is_some(), "function signature fact extracted");

	assert_eq!(Snapshot.Module_Target(Library, "Moved"), Some("Element/Demo/Source/Elsewhere.rs"));

	assert_eq!(super::Query::Require_Module_Target(&Snapshot, Library, "Moved").expect("module target"), "Element/Demo/Source/Elsewhere.rs");

	assert!(super::Query::Require_Module_Target(&Snapshot, Library, "Absent").is_err());

	assert_eq!(Snapshot.Owner(Library), Some("Demo"));

	assert_eq!(Snapshot.Files_Of_Crate("Demo").len(), 2);

	assert_eq!(Snapshot.Files_Under("Element/Demo/Source").len(), 2);

	assert_eq!(Snapshot.Imports_At(Library).len(), 4);

	assert_eq!(Snapshot.Imports_Named("Alpha").len(), 1);

	assert_eq!(Snapshot.Importers_Of("Common::Thing::Exported").len(), 1);

	assert_eq!(Snapshot.Exports_At(Library).len(), 1);

	assert_eq!(Snapshot.Exports_Named("Exported").len(), 1);

	assert_eq!(Snapshot.Items_At(Library).len(), 3);

	assert_eq!(Snapshot.Items_Of_Kind(Common::Ontology::Migration::Inventory::ItemKind::Enum::Const).len(), 1);

	assert_eq!(Snapshot.Find_Tests(Library, "Root_Test").len(), 1);

	assert_eq!(Snapshot.Tests_Under("Element/Demo").len(), 1);

	assert_eq!(Snapshot.Modules_At(Library).len(), 1);

	assert_eq!(Snapshot.Modules_Of("Moved").len(), 1);

	let Test_Anchor = Snapshot.Resolve_Anchor(&format!("{Library}#Root_Test")).expect("test anchor");

	assert_eq!(Test_Anchor.Family, Common::Ontology::Migration::Inventory::AnchorKind::Enum::Test);

	assert_eq!(Test_Anchor.Key(), format!("{Library}#Root_Test"));

	let Item_Anchor = Snapshot.Resolve_Anchor(&format!("{Library}#Helper")).expect("item anchor");

	assert_eq!(Item_Anchor.Family, Common::Ontology::Migration::Inventory::AnchorKind::Enum::Item);

	let Declaration_Anchor = Snapshot.Resolve_Anchor(&format!("{Library}#RootType")).expect("declaration anchor");

	assert_eq!(Declaration_Anchor.Family, Common::Ontology::Migration::Inventory::AnchorKind::Enum::Declaration);

	assert!(Snapshot.Resolve_Anchor(&format!("{Library}#Missing")).is_err());

	assert!(Snapshot.Resolve_Anchor("not-an-anchor").is_err());

	super::Query::Require_Files(&Snapshot, &[Library, "Element/Demo/Source/Elsewhere.rs"]).expect("required files present");

	let Missing = super::Query::Require_Files(&Snapshot, &[Library, "Element/Demo/Source/Missing.rs"])
		.expect_err("missing file refused");

	assert!(Missing.contains("Missing.rs"), "{Missing}");

	super::Query::Require_Anchors(&Snapshot, &[&format!("{Library}#Root_Test"), &format!("{Library}#Helper")])
		.expect("anchors resolve");

	let Anchor_Error = super::Query::Require_Anchors(&Snapshot, &[&format!("{Library}#Missing")])
		.expect_err("missing anchor refused");

	assert!(Anchor_Error.contains("does not resolve"), "{Anchor_Error}");

	assert_eq!(Snapshot.Test_Anchor(Library, "Root_Test").expect("test-family anchor").Symbol, "Root_Test");

	assert!(Snapshot.Test_Anchor(Library, "RootType").is_err(), "declaration is not a test anchor");

	assert_eq!(Snapshot.Declaration_Anchor(Library, "RootType").expect("declaration-family anchor").Symbol, "RootType");

	assert_eq!(Snapshot.Item_Anchor(Library, "Helper").expect("item-family anchor").Symbol, "Helper");

	super::Query::Require_Test_Anchors(&Snapshot, &[&format!("{Library}#Root_Test")])
		.expect("test anchors resolve");

	assert!(super::Query::Require_Test_Anchors(&Snapshot, &[&format!("{Library}#RootType")]).is_err());

	assert_eq!(
		super::Query::Leaves_Under(&Snapshot, "Element/Demo/Source", &["rs"]),
		vec![
			String::from("Element/Demo/Source/Elsewhere.rs"),
			String::from(Library),
		],
		"derived leaves are filtered to the prefix and sorted by path"
	);

	assert!(
		super::Query::Leaves_Under(&Snapshot, "Element/Demo/Source", &["ts"]).is_empty(),
		"extension filter excludes non-matching leaves"
	);

	assert_eq!(
		super::Query::Leaves_Under(&Snapshot, "Element/Demo/Source", &[]).len(),
		2,
		"empty extension filter selects every leaf under the prefix"
	);

	assert!(
		super::Query::Leaves_Under(&Snapshot, "Element/Demo/Other", &["rs"]).is_empty(),
		"prefix boundary excludes unrelated directories"
	);
}

#[test]
fn TypeScriptImportsExportsAndFunctionItemsParse() {
	let Source = r#"
import Default, { Alpha as Beta, type Gamma } from "./Module";
import * as Namespace from "./Other";
import "./SideEffect";

export interface Shape { x: number; }

export { Local, Other as Renamed } from "./From";

export * from "./All";

export function Run() {}

export const Count = 1;

let Local = 2;

export default 1;
"#;
	let Module = "Element/Demo/Source/Module.ts";
	let Parsed = super::TypeScript::Parse(
		Module,
		"Demo",
		"Source::Module",
		Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		Source,
	)
	.expect("ts fixture parses");

	for Name in ["Default", "Beta", "Gamma", "Namespace"] {
		assert!(
			Parsed.Imports.iter().any(|Each| Each.Name == Name && Each.Language == Common::Ontology::Migration::Inventory::Language::Enum::TypeScript),
			"missing import {Name}"
		);
	}

	assert!(Parsed.Imports.iter().any(|Each| Each.Name == "*" && Each.Source == "./SideEffect"));

	assert!(Parsed.Imports.iter().all(|Each| Each.Digest.len() == 64 && Each.Line > 0));

	assert!(Parsed.Declarations.iter().any(|Each| Each.Name == "Shape"));

	assert!(Parsed.Items.iter().any(|Each| Each.Name == "Run" && Each.Item == Common::Ontology::Migration::Inventory::ItemKind::Enum::Function));

	assert!(Parsed.Items.iter().any(|Each| Each.Name == "Count" && Each.Item == Common::Ontology::Migration::Inventory::ItemKind::Enum::Const));

	assert!(Parsed.Items.iter().any(|Each| Each.Name == "Local" && Each.Item == Common::Ontology::Migration::Inventory::ItemKind::Enum::Variable));

	assert!(Parsed.Exports.iter().any(|Each| Each.Name == "Count" && Each.Source.is_empty()));

	for (Name, Expected_Source) in [
		("Shape", ""),
		("Local", "./From"),
		("Renamed", "./From"),
		("*", "./All"),
		("Run", ""),
		("default", ""),
	] {
		assert!(
			Parsed.Exports.iter().any(|Each| Each.Name == Name && Each.Source == Expected_Source),
			"missing export {Name} from {Expected_Source}"
		);
	}

	let Snapshot = super::Finalize::Assemble(super::Finalize::Parts {
		Files: vec![File_Row(Module)],
		Declarations: Parsed.Declarations,
		Tests: Parsed.Tests,
		Items: Parsed.Items,
		Imports: Parsed.Imports,
		Exports: Parsed.Exports,
		Facts: Parsed.Facts,
		..super::Finalize::Parts::default()
	})
	.expect("assembled ts snapshot valid");

	let Run_Anchor = Snapshot.Resolve_Anchor(&format!("{Module}#Run")).expect("ts function anchor");

	assert_eq!(Run_Anchor.Family, Common::Ontology::Migration::Inventory::AnchorKind::Enum::Item);

	let Run_Signature = Snapshot.Signature("Demo::Source::Module::Run").expect("ts function signature fact");

	assert_eq!(Run_Signature.Family, Common::Ontology::Migration::Inventory::FactFamily::Enum::FunctionSignature);

	assert!(Run_Signature.Signature.contains("Run"), "{}", Run_Signature.Signature);

	let Shape_Signature = Snapshot.Signature("Demo::Source::Module::Shape").expect("ts type signature fact");

	assert_eq!(Shape_Signature.Family, Common::Ontology::Migration::Inventory::FactFamily::Enum::TypeSignature);

	assert_eq!(Snapshot.Items_Of_Kind(Common::Ontology::Migration::Inventory::ItemKind::Enum::Variable).len(), 1);

	assert_eq!(Snapshot.Items_Of_Kind(Common::Ontology::Migration::Inventory::ItemKind::Enum::Const).len(), 1);
}

#[test]
fn CargoFeaturesAndTargetsParseFacts() {
	let Value: toml::Value = toml::from_str(r#"
[package]
name = "Demo"

[lib]
name = "DemoLib"
path = "Source/Library.rs"

[[bin]]
name = "Demo"
path = "Source/Main.rs"

[[test]]
name = "Law"
path = "Test/Law.rs"

[[bench]]
name = "Speed"
path = "Benchmark/Speed.rs"

[[example]]
name = "NoPath"

[features]
default = ["Fast"]
Fast = []
Slow = []
"#)
	.expect("manifest parses");

	let Features = super::Cargo::Features(&Value);

	assert_eq!(Features.len(), 3);

	assert!(Features.iter().any(|Each| Each.Name == "default" && Each.Default));

	assert!(Features.iter().any(|Each| Each.Name == "Fast" && Each.Default));

	assert!(Features.iter().any(|Each| Each.Name == "Slow" && !Each.Default));

	let Targets = super::Cargo::Targets(
		&Value,
		std::path::Path::new("."),
		"Demo",
		"Source",
		"Library.rs",
	);

	assert!(Targets.iter().any(|Each| Each.Name == "DemoLib" && Each.Kind == Common::Ontology::Migration::Inventory::CargoTargetKind::Enum::Lib && Each.Path == "Source/Library.rs"));

	assert!(Targets.iter().any(|Each| Each.Name == "Demo" && Each.Kind == Common::Ontology::Migration::Inventory::CargoTargetKind::Enum::Bin));

	assert!(Targets.iter().any(|Each| Each.Name == "Law" && Each.Kind == Common::Ontology::Migration::Inventory::CargoTargetKind::Enum::Test && Each.Path == "Test/Law.rs"));

	assert!(Targets.iter().any(|Each| Each.Name == "Speed" && Each.Kind == Common::Ontology::Migration::Inventory::CargoTargetKind::Enum::Bench));

	assert!(!Targets.iter().any(|Each| Each.Kind == Common::Ontology::Migration::Inventory::CargoTargetKind::Enum::Example), "unresolvable example target is skipped");
}

#[test]
fn CacheReusesIdenticalContentKeyAndRefusesStaleDigest() {
	let mut State = super::Cache::New();

	let Request = super::Cache::Request {
		Root: String::from("Root"),
		Path: String::from("Element/Demo/Source/Library.rs"),
		Digest: Digest("one"),
		Crate: String::from("Demo"),
		Module_Path: String::new(),
		Origin: Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		Known_Files_Digest: Digest("files"),
	};

	assert!(super::Cache::Take(&mut State, &Request).is_none());

	let Facts = super::Cache::Facts {
		Declarations: vec![Declaration_Row("Element/Demo/Source/Library.rs", "Thing", 2)],
		..super::Cache::Facts::default()
	};

	super::Cache::Put(&mut State, Request.clone(), Facts);

	assert_eq!(super::Cache::Len(&State), 1);

	assert_eq!(super::Cache::Take(&mut State, &Request).expect("reused").Declarations.len(), 1);

	let mut Changed_Digest = Request.clone();

	Changed_Digest.Digest = Digest("two");

	assert!(super::Cache::Take(&mut State, &Changed_Digest).is_none(), "stale content digest is never reused");

	let mut Changed_Files = Request.clone();

	Changed_Files.Known_Files_Digest = Digest("files2");

	assert!(super::Cache::Take(&mut State, &Changed_Files).is_none(), "changed file set reparses module targets");

	let mut Changed_Origin = Request.clone();

	Changed_Origin.Origin = Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Generated;

	assert!(super::Cache::Take(&mut State, &Changed_Origin).is_none());
}

#[test]
fn SnapshotsReparseChangedDigestsAndReuseUnchangedFiles() {
	let Root = TestSupport::Scratch::Dir::Fn("land-source-inventory", "cache");

	TestSupport::Scratch::Write::Fn(
		&Root,
		"Element/Demo/Cargo.toml",
		"[package]
name = "Demo"
[lib]
path = "Source/Library.rs"
",
	);

	TestSupport::Scratch::Write::Fn(&Root, "Element/Demo/Source/Library.rs", "pub struct Thing;
");

	let mut State = super::Cache::New();

	let First = super::Scan::Snapshot_Cached(&Root, &mut State).expect("first fixture scan");

	assert_eq!(State.Parsed, 1);

	assert_eq!(State.Reused, 0);

	assert_eq!(First.Crates.len(), 1);

	assert_eq!(First.Crates[0].Name, "Demo");

	assert_eq!(First.Targets.iter().filter(|Each| Each.Kind == Common::Ontology::Migration::Inventory::CargoTargetKind::Enum::Lib).count(), 1);

	assert!(First.Features_Of("Demo").is_empty());

	let Second = super::Scan::Snapshot_Cached(&Root, &mut State).expect("second fixture scan");

	assert_eq!(State.Parsed, 0);

	assert_eq!(State.Reused, 1);

	assert_eq!(Second, First);

	TestSupport::Scratch::Write::Fn(&Root, "Element/Demo/Source/Library.rs", "pub struct Thing;

pub struct Other;
");

	let Third = super::Scan::Snapshot_Cached(&Root, &mut State).expect("third fixture scan");

	assert_eq!(State.Parsed, 1);

	assert_eq!(State.Reused, 0);

	assert_ne!(Third, First);

	assert_eq!(Third.Declarations.len(), 2);

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn SnapshotRefusesAmbiguousAnchorsDuplicateItemsMissingFilesAndCrates() {
	let Path = "Element/Demo/Source/Library.rs";

	let Ambiguous = super::Finalize::Assemble(super::Finalize::Parts {
		Files: vec![File_Row(Path)],
		Declarations: vec![Declaration_Row(Path, "Thing", 1)],
		Items: vec![Item_Row(Path, "Thing", 2)],
		..super::Finalize::Parts::default()
	})
	.expect("same name across declaration and item family is a valid snapshot");

	let Error = Ambiguous.Resolve_Anchor(&format!("{Path}#Thing")).expect_err("ambiguous anchor refused");

	assert!(Error.contains("ambiguous"), "{Error}");

	let Snapshot = Sample_Snapshot();

	let mut Duplicate_Item = Snapshot.clone();

	Duplicate_Item.Items.push(Duplicate_Item.Items[0].clone());

	let Error = Duplicate_Item.Validate().expect_err("duplicate item TypeID refused");

	assert!(Error.contains("declared twice"), "{Error}");

	let mut Missing_File = Snapshot.clone();

	Missing_File.Items[0].Path = String::from("Element/Demo/Source/Missing.rs");

	let Error = Missing_File.Validate().expect_err("item missing file refused");

	assert!(Error.contains("missing file"), "{Error}");

	let mut Bad_Digest = Snapshot.clone();

	Bad_Digest.Imports[0].Digest = String::from("not-a-digest");

	let Error = Bad_Digest.Validate().expect_err("bad import digest refused");

	assert!(Error.contains("64 lowercase hex"), "{Error}");

	let mut Missing_Crate = Snapshot.clone();

	Missing_Crate.Features[0].Crate = String::from("Ghost");

	let Error = Missing_Crate.Validate().expect_err("feature missing crate refused");

	assert!(Error.contains("missing crate"), "{Error}");

	let mut Unowned_File = Snapshot.clone();

	Unowned_File.Files.push(File_Row("Element/Ghost/Source/Library.rs"));

	Unowned_File.Files[1].Crate = String::from("Ghost");

	let Error = Unowned_File.Validate().expect_err("file missing crate row refused");

	assert!(Error.contains("missing crate"), "{Error}");
}

#[test]
fn RustFactFamiliesExtractAndQueryTypedViews() {
	let Library = "Element/Demo/Source/Library.rs";
	let Source = r#"
use Common::Thing;

#[cfg(feature = "Reactor")]
pub fn Gated() {}

#[cfg(not(feature = "Legacy"))]
pub const LIMIT: usize = 1;

pub struct Shape { pub x: u8 }

mod Inner {
	pub fn Inner_Fn() {}
}

pub const Const: [Descriptor; 1] = [
	Descriptor {
		ID: "R1",
		Shell: "Browser",
		Workbench: "Server",
		ExtensionHost: "ServerNode",
		Transport: "ServerWS",
		Policy: PolicyKind::Enum::Disabled,
		Status: "wired",
		Title: "Pure Node server",
	},
];

DefineChannels! { Alpha => "alpha:one", Beta => "beta:two", }

macro_rules! Define_Derived_Kind_Table {
	($Callback:ident) => {
		$Callback! {
			DemoKind {
				Doc: "Demo rows.",
				Name: "DemoKind",
				Table: "DerivedDemoKind",
				Producer: "Maintain.Demo",
				Version: 2,
				Tag: 9,
				Columns: [
					Text("Alpha"),
					Flag("Beta"),
					Unsigned("Count")
				],
				Slots: Full
			}
		}
	};
}
"#;
	let Known = bbtree::unsync::BBTreeSet::new();
	let Parsed = super::Rust::Parse(
		Library,
		"Demo",
		"",
		Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		Source,
		&Known,
	)
	.expect("rust facts fixture parses");

	let Snapshot = super::Finalize::Assemble(super::Finalize::Parts {
		Files: vec![File_Row(Library)],
		Modules: Parsed.Modules,
		Declarations: Parsed.Declarations,
		Tests: Parsed.Tests,
		Items: Parsed.Items,
		Imports: Parsed.Imports,
		Exports: Parsed.Exports,
		Facts: Parsed.Facts,
		..super::Finalize::Parts::default()
	})
	.expect("facts snapshot valid");

	assert!(!Snapshot.Facts.is_empty());

	let Gated = Snapshot.Signature("Demo::Gated").expect("function signature");

	assert_eq!(Gated.Family, Common::Ontology::Migration::Inventory::FactFamily::Enum::FunctionSignature);

	assert!(Gated.Signature.contains("fn Gated"), "{}", Gated.Signature);

	let Shape = Snapshot.Signature("Demo::Shape").expect("type signature");

	assert_eq!(Shape.Family, Common::Ontology::Migration::Inventory::FactFamily::Enum::TypeSignature);

	assert!(Shape.Signature.contains("struct Shape"), "{}", Shape.Signature);

	let Route = Snapshot.Route("R1").expect("route fact");

	assert_eq!(Route.Shell, "Browser");

	assert_eq!(Route.Workbench, "Server");

	assert_eq!(Route.Policy, "Disabled");

	assert_eq!(Route.Title, "Pure Node server");

	assert_eq!(Snapshot.Routes().len(), 1);

	let Wire = Snapshot.Wire("Alpha").expect("channel wire");

	assert_eq!(Wire.Wire, "alpha:one");

	assert_eq!(Wire.Family, Common::Ontology::Migration::Inventory::FactFamily::Enum::IpcChannel);

	assert_eq!(Snapshot.Channels().len(), 2);

	assert!(Snapshot.Events().is_empty());

	let Schema = Snapshot.Schema("DemoKind").expect("schema fact");

	assert_eq!(Schema.Table, "DerivedDemoKind");

	assert_eq!(Schema.Producer, "Maintain.Demo");

	assert_eq!(Schema.Version, 2);

	assert_eq!(Schema.Tag, 9);

	assert_eq!(Schema.Slots, "Full");

	assert_eq!(Schema.Columns.len(), 3);

	assert_eq!(Schema.Columns[0].Name, "Alpha");

	assert_eq!(Schema.Columns[0].Shape, "Text");

	assert_eq!(Schema.Columns[2].Name, "Count");

	assert_eq!(Snapshot.Schema_Columns("DemoKind").len(), 3);

	let Gated_By = Snapshot.Feature_Gates_Of("Reactor");

	assert_eq!(Gated_By.len(), 1);

	assert_eq!(Gated_By[0].Owner, "Demo::Gated");

	assert!(!Gated_By[0].Negated);

	let Legacy = Snapshot.Feature_Gates_Of("Legacy");

	assert_eq!(Legacy.len(), 1);

	assert!(Legacy[0].Negated);

	assert_eq!(Snapshot.Ownership_Of(Library).expect("ownership").Owner(), "Demo");

	let Edges = Snapshot.Module_Edges();

	assert!(Edges.iter().any(|Each| Each.Kind == Common::Ontology::Migration::Inventory::ModuleEdgeKind::Enum::Child && Each.To == "Inner"));

	assert!(Edges.iter().any(|Each| Each.Kind == Common::Ontology::Migration::Inventory::ModuleEdgeKind::Enum::Import && Each.To == "Common::Thing"));

	assert_eq!(Snapshot.Module_Children("").len(), 1);
}

#[test]
fn GeneratedHeaderFactsRecordOwnerAndMarker() {
	let Root = TestSupport::Scratch::Dir::Fn("land-source-inventory", "generated");

	TestSupport::Scratch::Write::Fn(
		&Root,
		"Element/Demo/Cargo.toml",
		"[package]
name = "Demo"
[lib]
path = "Source/Library.rs"
",
	);

	TestSupport::Scratch::Write::Fn(
		&Root,
		"Element/Demo/Source/Library.rs",
		"//! # Demo Module
//! ## Details
// AUTO-GENERATED by Maintain Codegen
// Source: Element/Demo/Source/Template.ts
// Regenerate: cargo run -q -p Maintain -- Codegen Tier

pub struct GeneratedThing;
",
	);

	let Snapshot = super::Derive_Snapshot_Uncached(&Root).expect("generated fixture scan");

	let Path = "Element/Demo/Source/Library.rs";

	let Artifact = Snapshot.Artifact(Path).expect("generated artifact fact");

	assert_eq!(Artifact.Owner.as_deref(), Some("Maintain Codegen"));

	assert!(Artifact.Marker.as_deref().unwrap_or_default().contains("AUTO-GENERATED"));

	assert_eq!(Artifact.Source.as_deref(), Some("Element/Demo/Source/Template.ts"));

	assert_eq!(Artifact.Regenerate.as_deref(), Some("cargo run -q -p Maintain -- Codegen Tier"));

	assert_eq!(Artifact.Origin, Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Generated);

	assert_eq!(Snapshot.Generated_Artifacts().len(), 1);

	assert_eq!(Snapshot.File(Path).expect("file row").Origin, Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Generated);

	assert_eq!(Snapshot.Doc_Headings(Path).len(), 2);

	assert_eq!(Snapshot.Doc_Headings(Path)[0].Text, "Demo Module");

	assert_eq!(Snapshot.Doc_Headings(Path)[1].Text, "Details");

	assert!(!Snapshot.Doc_Anchors().is_empty());

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn V3FactFamiliesExtractAndQueryTypedViews() {
	let Library = "Element/Demo/Source/Library.rs";
	let Source = r#"
pub const Named_Rows: [Named; 2] = [
	Named { Name: "Server", Policy: PolicyKind::Enum::Disabled, Base: "" },
	Named { Name: "IPC", Policy: PolicyKind::Enum::Loopback, Base: "R44" },
];

pub const Extra_Presets: [ExtraPreset; 1] = [
	ExtraPreset {
		Name: "Offline",
		Shell: "Browser",
		Workbench: "Bundled",
		ExtensionHost: "CocoonNode",
		Transport: "None",
		Compile: &[],
		Axes: Axes::None,
	},
];

pub const Capabilities: &[CapabilityRow] = &[
	CapabilityRow::New(
		"IPC",
		"Host",
		"Mountain",
		&["Mountain", "Node"],
		"IPC tier",
	).Strategy(Strategy::RustNativeHostBoundary)
	.Tier_Gate(TierGate::Routed),
];

pub const Features: &[FeatureRow] = &[
	FeatureRow::New(
		"RouteServer",
		"Mountain",
		"Route",
		Strategy::RustNativeHostBoundary,
		Policy::Route,
		"Server branch",
	).Requires(&["RouteA", "RouteB"])
	.Workbenches(&["Server"])
	.Hooks(&["hook-a"]),
];

Define_Rest_Preset!(ContainersPreset, "Bundle.Workbench", "All", "Rest.Bundle.Workbench.Variant");

Define_Rest_Preset!(GuardedPreset, "Bundle.Workbench", "All", "Rest.Bundle.Workbench.Variant", "RestGuard");

Define_Rest_Projection!(pub Fn, Struct, Preset, Some_Source, "ID", "Body");

Define_Notice_Kind!(FactSubject, "Fact", crate::Surface::Descriptor::Struct);
"#;
	let Known = bbtree::unsync::BBTreeSet::new();
	let Parsed = super::Rust::Parse(
		Library,
		"Demo",
		"",
		Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		Source,
		&Known,
	)
	.expect("v3 fixture parses");

	let Snapshot = super::Finalize::Assemble(super::Finalize::Parts {
		Files: vec![File_Row(Library)],
		Modules: Parsed.Modules,
		Declarations: Parsed.Declarations,
		Tests: Parsed.Tests,
		Items: Parsed.Items,
		Imports: Parsed.Imports,
		Exports: Parsed.Exports,
		Facts: Parsed.Facts,
		..super::Finalize::Parts::default()
	})
	.expect("v3 facts snapshot valid");

	assert_eq!(Snapshot.Route_Presets().len(), 3);

	let Server = Snapshot.Route_Preset("Server").expect("named preset");

	assert_eq!(Server.Policy, "Disabled");

	assert_eq!(Server.Base, "");

	let Ipc = Snapshot.Route_Preset("IPC").expect("alias preset");

	assert_eq!(Ipc.Policy, "Loopback");

	assert_eq!(Ipc.Base, "R44");

	let Offline = Snapshot.Route_Preset("Offline").expect("extra preset");

	assert_eq!(Offline.Shell, "Browser");

	assert_eq!(Offline.Workbench, "Bundled");

	assert_eq!(Offline.Transport, "None");

	let Tier = Snapshot.Tier("IPC").expect("tier capability");

	assert_eq!(Tier.Domain, "Host");

	assert_eq!(Tier.Default, "Mountain");

	assert_eq!(Tier.Values, vec![String::from("Mountain"), String::from("Node")]);

	assert_eq!(Tier.Description, "IPC tier");

	assert_eq!(Snapshot.Tiers().len(), 1);

	let Feature = Snapshot.Declared_Feature("RouteServer").expect("feature row");

	assert_eq!(Feature.Owner, "Mountain");

	assert_eq!(Feature.Domain, "Route");

	assert_eq!(Feature.Strategy, "RustNativeHostBoundary");

	assert_eq!(Feature.Policy, "Route");

	assert_eq!(Feature.Description, "Server branch");

	assert_eq!(Feature.Requires, vec![String::from("RouteA"), String::from("RouteB")]);

	assert_eq!(Feature.Workbenches, vec![String::from("Server")]);

	assert_eq!(Feature.Hooks, vec![String::from("hook-a")]);

	assert_eq!(Snapshot.Declared_Features().len(), 1);

	let Preset = Snapshot.Rest_Preset("ContainersPreset").expect("rest preset");

	assert_eq!(Preset.Capability, "Bundle.Workbench");

	assert_eq!(Preset.Tier, "All");

	assert_eq!(Preset.Generator, "Rest.Bundle.Workbench.Variant");

	assert_eq!(Preset.Guard, None);

	assert_eq!(Snapshot.Rest_Preset("GuardedPreset").expect("guarded preset").Guard.as_deref(), Some("RestGuard"));

	assert_eq!(Snapshot.Rest_Presets().len(), 2);

	let Projection = Snapshot.Rest_Projection("Fn").expect("rest projection");

	assert_eq!(Projection.Kind, "Struct");

	assert_eq!(Projection.Preset, "Preset");

	assert_eq!(Snapshot.Rest_Projections().len(), 1);

	let Notice = Snapshot.Notice_Kind("FactSubject").expect("notice kind");

	assert_eq!(Notice.Label, "Fact");

	assert!(Notice.Body.contains("Surface"), "{}", Notice.Body);

	assert_eq!(Snapshot.Notice_Kinds().len(), 1);
}

#[test]
fn IpcRouteTupleTablesExtractAndQuery() {
	let Alias_Path = "Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Alias.rs";
	let Swallow_Path = "Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Swallow.rs";
	let Known = bbtree::unsync::BBTreeSet::new();
	let Alias = super::Rust::Parse(
		Alias_Path,
		"Common",
		"",
		Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		"pub const Const: &[(&str, &str)] = &[(\"localFilesystem\", \"file\"), (\"localGit\", \"git\")];",
		&Known,
	)
	.expect("alias table parses");
	let Swallow = super::Rust::Parse(
		Swallow_Path,
		"Common",
		"",
		Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		"pub const Const: &[(&str, &str, &str)] = &[(\"statusbar:set\", \"Native\", \"Wind\")];",
		&Known,
	)
	.expect("swallow table parses");
	let Mut_Facts = {
		let mut Values = Alias.Facts;
		Values.extend(Swallow.Facts);
		Values
	};
	let Snapshot = super::Finalize::Assemble(super::Finalize::Parts {
		Files: vec![File_Row(Alias_Path), File_Row(Swallow_Path)],
		Facts: Mut_Facts,
		..super::Finalize::Parts::default()
	})
	.expect("ipc route snapshot valid");

	assert_eq!(Snapshot.Ipc_Route_Table("Alias").len(), 2);

	assert_eq!(Snapshot.Ipc_Route("Alias", "localGit").expect("alias row").Value, "git");

	let Row = Snapshot.Ipc_Route("Swallow", "statusbar:set").expect("swallow row");

	assert_eq!(Row.Value, "Native");

	assert_eq!(Row.Extra, "Wind");

	assert_eq!(Snapshot.Ipc_Routes().len(), 3);
}

fn Digest(Value: &str) -> String { Hosted::Digest::Bytes::Fn(Value.as_bytes()) }

fn Item_Row(Path: &str, Name: &str, Line: u64) -> Common::Ontology::Migration::Inventory::ItemRow::Struct {
	Common::Ontology::Migration::Inventory::ItemRow::Struct {
		TypeID: format!("Demo::{Name}"),
		Name: Name.to_string(),
		Crate: String::from("Demo"),
		Module: String::from(""),
		Path: Path.to_string(),
		Item: Common::Ontology::Migration::Inventory::ItemKind::Enum::Function,
		Origin: Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		Language: Common::Ontology::Migration::Inventory::Language::Enum::Rust,
		Digest: Digest(&format!("{Path}:{Line}")),
		Line,
	}
}

fn File_Row(Path: &str) -> Common::Ontology::Migration::Inventory::FileRow::Struct {
	Common::Ontology::Migration::Inventory::FileRow::Struct {
		Path: Path.to_string(),
		Crate: String::from("Demo"),
		ModulePath: String::from(""),
		Language: Common::Ontology::Migration::Inventory::Language::Enum::Rust,
		Origin: Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		Digest: Digest(Path),
		Bytes: 1,
	}
}

fn Declaration_Row(Path: &str, Name: &str, Line: u64) -> Common::Ontology::Migration::Inventory::DeclarationRow::Struct {
	Common::Ontology::Migration::Inventory::DeclarationRow::Struct {
		TypeID: format!("Demo::{Name}"),
		Name: Name.to_string(),
		Crate: String::from("Demo"),
		Module: String::from(""),
		Path: Path.to_string(),
		Declaration: Common::Ontology::Migration::Entry::DeclarationKind::Enum::Struct,
		Origin: Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
		Language: Common::Ontology::Migration::Inventory::Language::Enum::Rust,
		Digest: Digest(&format!("{Path}:{Line}")),
		Line,
	}
}

fn Sample_Snapshot() -> Common::Ontology::Migration::Inventory::Snapshot::Struct {
	let Path = "Element/Demo/Source/Library.rs";

	Common::Ontology::Migration::Inventory::Snapshot::Struct {
		Files: vec![File_Row(Path)],
		Modules: vec![Common::Ontology::Migration::Inventory::ModuleRow::Struct {
			Path: Path.to_string(),
			ParentModule: String::from(""),
			Name: String::from("Inline"),
			ModulePath: String::from("Inline"),
			Inline: true,
			Target: None,
			Origin: Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
			Line: 1,
		}],
		Declarations: vec![Declaration_Row(Path, "Thing", 2)],
		Tests: vec![Common::Ontology::Migration::Inventory::TestRow::Struct {
			Path: Path.to_string(),
			ModulePath: String::from("Inline"),
			Name: String::from("Works"),
			TestKind: Common::Ontology::Migration::Inventory::TestKind::Enum::TestFn,
			Line: 3,
			Digest: Digest("Works"),
		}],
		Items: vec![Item_Row(Path, "Helper", 4)],
		Imports: vec![Common::Ontology::Migration::Inventory::ImportRow::Struct {
			Path: Path.to_string(),
			Crate: String::from("Demo"),
			Module: String::from(""),
			Language: Common::Ontology::Migration::Inventory::Language::Enum::Rust,
			Origin: Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
			Name: String::from("Thing"),
			Source: String::from("Common::Thing"),
			Line: 1,
			Digest: Digest("import"),
		}],
		Exports: vec![Common::Ontology::Migration::Inventory::ExportRow::Struct {
			Path: Path.to_string(),
			Crate: String::from("Demo"),
			Module: String::from(""),
			Language: Common::Ontology::Migration::Inventory::Language::Enum::Rust,
			Origin: Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
			Name: String::from("Thing"),
			Source: String::from("Common::Thing"),
			Line: 1,
			Digest: Digest("export"),
		}],
		Crates: vec![Common::Ontology::Migration::Inventory::CrateRow::Struct {
			Name: String::from("Demo"),
			Dir: String::from("Element/Demo"),
			SourceRoot: String::from("Source"),
			Lib: Some(String::from("Source/Library.rs")),
		}],
		Features: vec![Common::Ontology::Migration::Inventory::CargoFeatureRow::Struct {
			Crate: String::from("Demo"),
			Name: String::from("default"),
			Default: true,
		}],
		Targets: vec![Common::Ontology::Migration::Inventory::CargoTargetRow::Struct {
			Crate: String::from("Demo"),
			Name: String::from("Demo"),
			Kind: Common::Ontology::Migration::Inventory::CargoTargetKind::Enum::Lib,
			Path: String::from("Source/Library.rs"),
		}],
		Facts: vec![Common::Ontology::Migration::Inventory::FactRow::Struct {
			Family: Common::Ontology::Migration::Inventory::FactFamily::Enum::FunctionSignature,
			Owner: String::from("Demo::Helper"),
			Attribute: String::from("Signature"),
			Value: String::from("fn Helper ()"),
			Path: Path.to_string(),
			Crate: String::from("Demo"),
			Module: String::from(""),
			Origin: Common::Ontology::Migration::Entry::DeclarationOrigin::Enum::Authored,
			Language: Common::Ontology::Migration::Inventory::Language::Enum::Rust,
			Line: 4,
			Digest: Digest("signature"),
			Flag: false,
		}],
	}
}
