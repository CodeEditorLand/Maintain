//! # Implementation::Derive::Test: Unit tests for the implementation-ledger parsers and declared stage inputs.

#[test]
fn UsizeConstReadsSpacedAndTightDeclarations() {
	let Text = "pub const ENTRY_COUNT: usize = 2121usize;\n\npub const OTHER:usize = 3usize;\n";

	assert_eq!(UsizeConst(Text, "ENTRY_COUNT"), 2121);

	assert_eq!(UsizeConst(Text, "OTHER"), 3);

	assert_eq!(UsizeConst(Text, "ABSENT"), 0);
}

#[test]
fn ArmLiteralsSkipsCommentsAndKeepsMultiLineArms() {
	let Expected: BBTreeSet<String> =
		["A", "B", "C"].into_iter().map(String::from).collect();

	assert_eq!(
		ArmLiterals(
			"// \"Commented\" => nope\n/* \"Blocked\" | nope */\n\"A\" |\n\"B\" => 1,\n\"C\" => 2,\n"
		),
		Expected
	);
}

#[test]
fn RootsDropSubmoduleLeaves() {
	let All: Vec<String> = [
		"VSCodeAPI/commands/executeCommand",
		"VSCodeAPI/commands/executeCommand/Contract",
		"VSCodeAPI/commands/executeCommand/Contract/EVIDENCE",
		"VSCodeAPI/env/appHost",
		"VSCodeAPI/env/appHost/Effect",
	]
	.into_iter()
	.map(String::from)
	.collect();

	let Expected: Vec<String> =
		["VSCodeAPI/commands/executeCommand", "VSCodeAPI/env/appHost"]
			.into_iter()
			.map(String::from)
			.collect();

	assert_eq!(Roots("VSCodeAPI", &All), Expected);
}

#[test]
fn DeclaredInputListHasUniqueIDsAndRefusesUndeclaredReads() {
	let Declared = Declared::All();

	let mut IDs: BBTreeSet<&str> = BBTreeSet::new();

	for Each in Declared {
		assert!(IDs.insert(Each.ID), "duplicate declared input {}", Each.ID);

		assert!(!Each.Path.is_empty(), "empty declared path for {}", Each.ID);
	}

	let Root =
		TestSupport::Scratch::Dir::Fn("land-implementation-declared", "root");

	assert!(Declared::Read(&Root, "Missing.Input").is_err());

	assert!(Declared::Read(&Root, "Mountain.HandlerFiles").is_err());

	assert_eq!(
		Declared::Path("Rest.Commands").expect("commands key"),
		"Element/Rest/Generated/Fact/commands.json"
	);
}

#[test]
fn DeclaredInputDigestChangesWithFileFactAndInFlight() {
	let Temp = Temp("inputs");

	let Root = &Temp.Root;

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	Store::Lifecycle::Event::Write(&Store_Path, &[])
		.expect("create fact store");

	let Base = Declared::Input_Digest(Root, &[]).expect("base input digest");

	assert_eq!(
		Base,
		Declared::Input_Digest(Root, &[]).expect("repeated input digest")
	);

	let Presets = Root.join(
		Declared::Path("Common.RoutePresets").expect("declared presets path"),
	);

	if let Some(Parent) = Presets.parent() {
		std::fs::create_dir_all(Parent).expect("create presets directory");
	}

	std::fs::write(&Presets, "pub const X: usize = 1;\n")
		.expect("write presets");

	let File_Changed =
		Declared::Input_Digest(Root, &[]).expect("file-changed input digest");

	assert_ne!(File_Changed, Base);

	let Event = Store::Lifecycle::Event::Type {
		Service: String::from("service"),

		Name: String::from("changed"),

		Signature: String::from("signature"),

		Module: String::from("module"),

		Line: 1,
	};

	Store::Lifecycle::Event::Write(&Store_Path, &[Event])
		.expect("write fact row");

	let Fact_Changed =
		Declared::Input_Digest(Root, &[]).expect("fact-changed input digest");

	assert_ne!(Fact_Changed, File_Changed);

	let Overlay = Flight {
		Task: String::from("task"),

		Agent: String::from("agent"),

		State: String::from("active"),

		Scope: vec![String::from("Element/Maintain")],

		Affects: vec![String::from("ImplementationState")],
	};

	let In_Flight_Changed = Declared::Input_Digest(Root, &[Overlay])
		.expect("in-flight input digest");

	assert_ne!(In_Flight_Changed, Fact_Changed);

	let Generator = Declared::Generator().expect("generator identity");

	assert!(Generator.starts_with("Maintain.Derive.Implementation@"));

	assert!(Generator.contains("Land.ImplementationState/1"));

	let Identity = Declared::Identity(Root, &[]).expect("stage identity");

	assert_eq!(Identity.Input_Digest, Fact_Changed);

	assert!(Identity.Key().is_ok());
}

#[test]
fn PublishSkipsDerivationBeforeFnOnCacheHitAndRebuildsOnChangedInputOrOutput() {
	let Temp = Temp("stage");

	let Root = &Temp.Root;

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	Store::Lifecycle::Event::Write(&Store_Path, &[])
		.expect("create fact store");

	let Rows = vec![Implementation_Row("Meta/Schema")];

	Store::Derived::Replace::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::ImplementationState,
		&Rows,
	)
	.expect("seed implementation output");

	let Identity = Declared::Identity(Root, &[]).expect("stage identity");

	let Outputs = ::Generator::Provenance::Digest::Declared::Outputs::Fn(
		Root,
		&[Declared::Output],
	);

	assert_eq!(Outputs.len(), 1);

	let Parts: Vec<String> = Outputs
		.iter()
		.map(|Each| format!("{}\t{}", Each.At, Each.Digest))
		.collect();

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	let Digest = Hosted::Stage::Digest_Parts(&Refs);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Marker = Hosted::Stage::Cache::Marker::New(
		Declared::Stage,
		&Identity,
		&Digest,
		Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	let Decision =
		Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
			::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		});

	assert!(Decision.Is_Hit());

	assert_eq!(Decision.Cache(), Hosted::Stage::Cache_Status::Hit);

	assert_eq!(Decision.Why(), Hosted::Stage::Why_Rebuilt::Current);

	// The synthetic root has no derivation inputs: returning Ok(0) proves the
	// probe hit skipped `super::Fn::Fn` before the derivation scan.
	assert_eq!(super::Rows::Publish(Root, &[]).expect("cache hit publish"), 0);

	// Cold control: a fresh root has no marker and must not report a hit.
	let Cold = Temp("cold");

	let Cold_Store =
		Cold.Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	Store::Lifecycle::Event::Write(&Cold_Store, &[])
		.expect("create cold fact store");

	let Cold_Identity =
		Declared::Identity(&Cold.Root, &[]).expect("cold identity");

	let Cold_Decision = Hosted::Stage::Cache::Probe(
		&Hosted::Stage::Cache::Manager_Of(&Cold.Root),
		&Cold_Identity,
		|Outputs| {
			::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				&Cold.Root, Outputs,
			)
		},
	);

	assert_eq!(Cold_Decision.Cache(), Hosted::Stage::Cache_Status::Miss);

	assert_eq!(Cold_Decision.Why(), Hosted::Stage::Why_Rebuilt::Cold);

	assert!(super::Rows::Publish(&Cold.Root, &[]).is_err());

	// Input-changed control: changing one declared file changes the key and
	// forces re-derivation instead of reusing the stale marker.
	let Presets = Root.join(
		Declared::Path("Common.RoutePresets").expect("declared presets path"),
	);

	if let Some(Parent) = Presets.parent() {
		std::fs::create_dir_all(Parent).expect("create presets directory");
	}

	std::fs::write(&Presets, "pub const X: usize = 1;\n")
		.expect("write presets");

	let Changed_Identity =
		Declared::Identity(Root, &[]).expect("changed identity");

	assert_ne!(Changed_Identity.Input_Digest, Identity.Input_Digest);

	let Changed_Decision =
		Hosted::Stage::Cache::Probe(&Manager, &Changed_Identity, |Outputs| {
			::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		});

	assert_eq!(Changed_Decision.Cache(), Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Changed_Decision.Why(),
		Hosted::Stage::Why_Rebuilt::Input_Changed
	);

	assert!(super::Rows::Publish(Root, &[]).is_err());

	// Restore the input identity, then change only the output rows: the key
	// matches the marker but the recorded output digest no longer does.
	std::fs::remove_file(&Presets).expect("restore presets input");

	assert_eq!(
		Declared::Input_Digest(Root, &[]).expect("restored digest"),
		Identity.Input_Digest
	);

	let Other_Rows = vec![Implementation_Row("Meta/Basis")];

	Store::Derived::Replace::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::ImplementationState,
		&Other_Rows,
	)
	.expect("change implementation output");

	let Changed_Output_Decision =
		Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
			::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		});

	assert_eq!(
		Changed_Output_Decision.Cache(),
		Hosted::Stage::Cache_Status::Miss
	);

	assert_eq!(
		Changed_Output_Decision.Why(),
		Hosted::Stage::Why_Rebuilt::Output_Changed
	);

	assert!(super::Rows::Publish(Root, &[]).is_err());

	// Output-missing control: removing the store makes the declared section
	// absent, so the probe refuses the marker.
	std::fs::remove_file(&Store_Path).expect("remove store");

	let Missing_Decision =
		Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
			::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		});

	assert_eq!(Missing_Decision.Cache(), Hosted::Stage::Cache_Status::Miss);

	assert_eq!(
		Missing_Decision.Why(),
		Hosted::Stage::Why_Rebuilt::Output_Missing
	);
}

#[test]
fn DeclaredOutputsRecordsMissingOutputsAndProbesNeverHitPartialOrEmptyMarkers()
{
	let Temp = Temp("partial-outputs");

	let Root = &Temp.Root;

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	// No store yet: the declared output is missing and recorded with an empty
	// digest instead of being omitted from the marker.
	let Missing = ::Generator::Provenance::Digest::Declared::Outputs::Fn(
		Root,
		&[Declared::Output],
	);

	assert_eq!(Missing.len(), 1);

	assert_eq!(Missing[0].At, Declared::Output);

	assert!(Missing[0].Digest.is_empty());

	assert_eq!(
		::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
			Root, &Missing
		),
		Hosted::Stage::Cache::Output_State::Missing
	);

	// An empty recorded output list never proves a current output.
	assert_eq!(
		::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(Root, &[]),
		Hosted::Stage::Cache::Output_State::Missing
	);

	// Create the store section: the declared output now has a real digest and
	// the marker records it.
	Store::Lifecycle::Event::Write(&Store_Path, &[])
		.expect("create fact store");

	Store::Derived::Replace::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::ImplementationState,
		&[Implementation_Row("Meta/Schema")],
	)
	.expect("seed implementation output");

	let Present = ::Generator::Provenance::Digest::Declared::Outputs::Fn(
		Root,
		&[Declared::Output],
	);

	assert_eq!(Present.len(), 1);

	assert!(!Present[0].Digest.is_empty());

	let Identity = Declared::Identity(Root, &[]).expect("stage identity");

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Marker = Hosted::Stage::Cache::Marker::New(
		Declared::Stage,
		&Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Present),
		Present,
	);

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	let Hit = Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
		::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(Root, Outputs)
	});

	assert!(Hit.Is_Hit());

	// Removing the output makes the stage miss, never hit on a stale marker.
	std::fs::remove_file(&Store_Path).expect("remove store");

	let Miss = Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
		::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(Root, Outputs)
	});

	assert!(!Miss.Is_Hit());

	assert_eq!(Miss.Why(), Hosted::Stage::Why_Rebuilt::Output_Missing);

	// A partial regeneration recorded with an empty digest for the missing
	// output still misses.
	let Partial = ::Generator::Provenance::Digest::Declared::Outputs::Fn(
		Root,
		&[Declared::Output],
	);

	assert_eq!(Partial.len(), 1);

	assert!(Partial[0].Digest.is_empty());

	let Partial_Marker = Hosted::Stage::Cache::Marker::New(
		Declared::Stage,
		&Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Partial),
		Partial,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Identity,
		&Partial_Marker
	));

	let Partial_Decision =
		Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
			::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		});

	assert!(!Partial_Decision.Is_Hit());

	assert_eq!(
		Partial_Decision.Why(),
		Hosted::Stage::Why_Rebuilt::Output_Missing
	);

	// Record refuses an empty output list.
	let Empty_Marker = Hosted::Stage::Cache::Marker::New(
		Declared::Stage,
		&Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&[]),
		Vec::new(),
	);

	assert!(!Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Identity,
		&Empty_Marker
	));
}

#[test]
fn PublishRejectsCorruptPoisonedEvictedAndEmptyMarkers() {
	let Temp = Temp("negative-markers");

	let Root = &Temp.Root;

	let (Identity, Marker, Store_Path) = Seed_Implementation_Hit(Root);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Key = Identity.Key().expect("stage key");

	let Entry = Manager.Root().join(Key.Relative_Path());

	assert_eq!(super::Rows::Publish(Root, &[]).expect("hit publish"), 0);

	// Eviction makes the stage miss; the synthetic root then fails derivation
	// instead of reporting current.
	assert_eq!(Manager.Evict(&Key), Hosted::Cache::Manager::Evict::Removed);

	assert_eq!(
		Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
			::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		})
		.Why(),
		Hosted::Stage::Why_Rebuilt::Cold
	);

	assert!(super::Rows::Publish(Root, &[]).is_err());

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	assert_eq!(super::Rows::Publish(Root, &[]).expect("re-recorded hit"), 0);

	// A truncated entry is corrupt and misses until re-recorded.
	std::fs::write(&Entry, b"{\"Schema\":\"land.stage-cache/1\"")
		.expect("truncate marker");

	assert!(super::Rows::Publish(Root, &[]).is_err());

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	// A marker built for another identity written under this key is poison.
	let mut Other = Identity.clone();

	Other.Generator = String::from("other-generator");

	let Poison = Hosted::Stage::Cache::Marker::New(
		Declared::Stage,
		&Other,
		&Marker.Output_Digest,
		Marker.Outputs.clone(),
	);

	Manager.Write(&Key, &Poison).expect("write poisoned marker");

	assert_eq!(
		Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
			::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		})
		.Why(),
		Hosted::Stage::Why_Rebuilt::Unknown
	);

	assert!(super::Rows::Publish(Root, &[]).is_err());

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	// A tampered recorded output digest is refused.
	let mut Tampered = Marker.clone();

	Tampered.Output_Digest = String::from("tampered");

	Manager.Write(&Key, &Tampered).expect("write tampered marker");

	assert!(super::Rows::Publish(Root, &[]).is_err());

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	// An empty output marker written directly never hits.
	let Empty = Hosted::Stage::Cache::Marker::New(
		Declared::Stage,
		&Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&[]),
		Vec::new(),
	);

	Manager.Write(&Key, &Empty).expect("write empty marker");

	assert_eq!(
		Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
			::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		})
		.Why(),
		Hosted::Stage::Why_Rebuilt::Output_Missing
	);

	assert!(super::Rows::Publish(Root, &[]).is_err());

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	// A generator/owner version bump changes the producer identity and misses
	// with Generator_Changed instead of hitting the previous marker.
	let mut Bumped = Identity.clone();

	Bumped.Generator.push_str("+next");

	assert_eq!(
		Hosted::Stage::Cache::Probe(&Manager, &Bumped, |Outputs| {
			::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		})
		.Why(),
		Hosted::Stage::Why_Rebuilt::Generator_Changed
	);

	// A stale temp sibling from an interrupted write is ignored by the hit;
	// losing the published entry leaves only the temp and misses.
	let Temp_Entry = Entry.parent().expect("entry parent").join(format!(
		"{}interrupted.tmp",
		Hosted::Cache::Manager::Temp_Prefix
	));

	std::fs::write(&Temp_Entry, b"partial").expect("write temp sibling");

	assert_eq!(super::Rows::Publish(Root, &[]).expect("hit with temp"), 0);

	std::fs::remove_file(&Entry).expect("remove published entry");

	assert!(super::Rows::Publish(Root, &[]).is_err());

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	// The output must still be current: removing the store section misses.
	std::fs::remove_file(&Store_Path).expect("remove store");

	assert_eq!(
		Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
			::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		})
		.Why(),
		Hosted::Stage::Why_Rebuilt::Output_Missing
	);

	assert!(super::Rows::Publish(Root, &[]).is_err());
}

#[test]
fn PublishRestoresSectionFromSharedCacheAcrossWorktreeRoots() {
	let Temp = Temp("shared");

	let Workspace = Temp.Root.join("Workspace");

	let First = Workspace.join("First");

	let Second = Workspace.join("Second");

	std::fs::create_dir_all(&First).expect("first root");

	std::fs::create_dir_all(&Second).expect("second root");

	std::fs::create_dir_all(First.join("Target")).expect("first target");

	std::fs::create_dir_all(Second.join("Target")).expect("second target");

	std::fs::write(Workspace.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.expect("workspace manifest");

	let First_Store =
		First.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Second_Store =
		Second.join(Common::Profile::Layout::Build::StoreFile::Const);

	Store::Lifecycle::Event::Write(&First_Store, &[])
		.expect("create first store");

	Store::Lifecycle::Event::Write(&Second_Store, &[])
		.expect("create second store");

	let Rows = vec![Implementation_Row("Meta/Schema")];

	Store::Derived::Replace::Fn(
		&First_Store,
		Store::Derived::Kind::DerivedKindEnum::ImplementationState,
		&Rows,
	)
	.expect("seed first section");

	let First_Identity =
		Declared::Identity(&First, &[]).expect("first identity");

	let Second_Identity =
		Declared::Identity(&Second, &[]).expect("second identity");

	assert_eq!(First_Identity, Second_Identity);

	let Outputs = ::Generator::Provenance::Digest::Declared::Outputs::Fn(
		&First,
		&[Declared::Output],
	);

	let Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		Declared::Stage,
		&First_Identity,
		&Digest,
		Outputs,
	);

	let Manager = Hosted::Stage::Cache::Manager_Of(&First);

	let Other = Hosted::Stage::Cache::Manager_Of(&Second);

	assert_eq!(Manager.Root(), Other.Root());

	assert!(Hosted::Stage::Cache::Record_With(
		&Manager,
		&First,
		&First_Identity,
		&Marker,
		|Output| {
			::Generator::Provenance::Digest::Section::Read_Stage::Fn(&First, Output)
		},
	));

	assert!(
		Hosted::Stage::Cache::Object_Path(&Manager, &Digest)
			.expect("section object path")
			.is_file()
	);

	// The second worktree root has no section rows: Publish verifies and
	// restores the recorded section object, then reports the hit.
	assert_eq!(
		super::Rows::Publish(&Second, &[]).expect("restored publish"),
		0
	);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Second_Store,
			Store::Derived::Kind::DerivedKindEnum::ImplementationState,
		)
		.expect("restored rows"),
		Rows
	);

	// Clearing the section again restores from the verified object.
	Store::Derived::Replace::Fn(
		&Second_Store,
		Store::Derived::Kind::DerivedKindEnum::ImplementationState,
		&[],
	)
	.expect("clear section");

	assert_eq!(super::Rows::Publish(&Second, &[]).expect("second restore"), 0);

	assert_eq!(
		Store::Derived::Read::Fn(
			&Second_Store,
			Store::Derived::Kind::DerivedKindEnum::ImplementationState,
		)
		.expect("restored rows again"),
		Rows
	);

	// A corrupt section object refuses the restore; the synthetic root then
	// fails the derivation instead of reporting current.
	std::fs::write(
		Hosted::Stage::Cache::Object_Path(&Manager, &Digest)
			.expect("section object path"),
		b"poisoned",
	)
	.expect("corrupt section object");

	Store::Derived::Replace::Fn(
		&Second_Store,
		Store::Derived::Kind::DerivedKindEnum::ImplementationState,
		&[],
	)
	.expect("clear section again");

	assert!(super::Rows::Publish(&Second, &[]).is_err());
}

fn Seed_Implementation_Hit(
	Root: &std::path::Path,
) -> (Hosted::Stage::Cache::Identity, Hosted::Stage::Cache::Marker, PathBuf) {
	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	Store::Lifecycle::Event::Write(&Store_Path, &[])
		.expect("create fact store");

	Store::Derived::Replace::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::ImplementationState,
		&[Implementation_Row("Meta/Schema")],
	)
	.expect("seed implementation output");

	let Identity = Declared::Identity(Root, &[]).expect("stage identity");

	let Outputs = ::Generator::Provenance::Digest::Declared::Outputs::Fn(
		Root,
		&[Declared::Output],
	);

	let Marker = Hosted::Stage::Cache::Marker::New(
		Declared::Stage,
		&Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&Outputs),
		Outputs,
	);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	(Identity, Marker, Store_Path)
}

fn Implementation_Row(Key: &str) -> Store::Derived::Row::DerivedRowType {
	Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::ImplementationState,

		Key: Key.to_string(),

		Values: vec![Store::Derived::Column::DerivedColumn {
			Name: String::from("Section"),

			Value: Store::Derived::Value::DerivedValueEnum::Text(String::from(
				"Meta",
			)),
		}],

		Provenance: String::from(
			"Maintain.Derive.Implementation@Land.ImplementationState/1",
		),

		Source_Digest: String::new(),
	}
}

fn Temp(Label: &str) -> TestSupport::Scratch::Temp::Guard {
	static NEXT: AtomicUsize = AtomicUsize::new(0);

	let Temp = TestSupport::Scratch::Temp::Fn(
		"land-implementation",
		&format!("{Label}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
	);

	std::fs::create_dir_all(Temp.Root.join("Target")).expect("temp target");

	Temp
}

use std::{
	path::PathBuf,
	sync::atomic::{AtomicUsize, Ordering},
};

use bbtree::unsync::BBTreeSet;

use crate::{
	Declared,
	Parse::{ArmLiterals::Fn as ArmLiterals, UsizeConst::Fn as UsizeConst},
	Record::State::Flight::StateFlight as Flight,
	Surface::Roots::Fn as Roots,
};
