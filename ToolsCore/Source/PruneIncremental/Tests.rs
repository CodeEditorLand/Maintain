//! # ToolsCore::PruneIncremental::Tests: unit tests for incremental-prune candidate selection, guards and scope cleanup
//!
//! Unit tests for `ToolsCore::PruneIncremental` (`Maintain Clean`).
//!
//! Every fixture lives under the OS temp directory and is removed at the end
//! of its test. No test touches the Land `Target` tree. The active-process
//! guard is tested through the injected probe so the result never depends on
//! whether `cargo test` itself is running.

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};

use super::{
	Gc_Mode::Enum as Build_Gc_Mode,
	Build_Gc_Mode_From_Value::Fn as Build_Gc_Mode_From_Value,
	Candidate::Struct as Candidate,
	Options::Struct as Options,
	Parse_Bytes::Fn as Parse_Bytes,
	Render_JSON::Fn as Render_JSON,
	Run_With_Probe::Fn as Run_With_Probe,
	Scope::Enum as Scope,
	SectionReport::Struct as SectionReport,
	Session_Pattern::Const as Session_Pattern,
	Trash_Directory::Const as Trash_Directory,
	Candidate::Validate::Fn as Validate_Candidate,
	Options::Validate::Fn as Validate_Options,
	SectionReport::Validate::Fn as Validate_Section_Report,
};

fn TempDirectory(Name: &str) -> PathBuf {
	static Next: AtomicUsize = AtomicUsize::new(0);

	TestSupport::Scratch::Dir::Fn(
		"land-clean",
		&format!("{Name}-{}", Next.fetch_add(1, Ordering::Relaxed)),
	)
}

fn Write_File(Path: &Path, Bytes: usize) {
	let Parent = Path.parent().expect("write parent");

	let Name =
		Path.file_name().and_then(|Each| Each.to_str()).expect("write name");

	TestSupport::Scratch::Write::Fn(Parent, Name, &"0".repeat(Bytes));
}

fn Create_Session(Directory: &Path, Name: &str, Bytes: usize) -> PathBuf {
	let Full = Directory.join(Name);

	std::fs::create_dir_all(&Full).expect("create session");

	std::fs::write(Full.join("session.bin"), vec![0u8; Bytes])
		.expect("write session");

	Full
}

fn Tick() { std::thread::sleep(std::time::Duration::from_millis(12)); }

fn Quiet_Options(Scope: Scope, Apply: bool) -> Options {
	Options {
		Scope,

		Apply,

		Force: true,

		Keep: 1,

		TargetDir: None,

		Profile: None,

		Budget: None,

		JSON: false,
	}
}

fn Run_Quiet(Root: &Path, Options: &Options) -> super::Report::Struct {
	let Probe = || Vec::<String>::new();

	Run_With_Probe(Root, Options, &Probe)
}

#[test]
fn MissingTargetDirectoryReturnsOne() {
	let Root = TempDirectory("missing");

	assert_eq!(
		Run_Quiet(
			&Root,
			&Options {
				Scope: Scope::Incremental,

				Apply: false,

				Force: true,

				Keep: 1,

				TargetDir: Some(Root.join("NoSuchTarget")),

				Profile: None,

				Budget: None,

				JSON: false,
			},
		)
		.ExitCode,
		1
	);

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn DryRunKeepsEverySessionAndApplyRemovesStaleOnes() {
	let Root = TempDirectory("apply");

	let Target = Root.join("Target");

	let Incremental = Target.join("debug").join("incremental");

	let Older =
		Create_Session(&Incremental, "LibraryMountain-aaaaaaaa-debug", 2048);

	Tick();

	let Newer =
		Create_Session(&Incremental, "LibraryMountain-bbbbbbbb-debug", 1024);

	let Dry = Run_Quiet(&Root, &Quiet_Options(Scope::Incremental, false));

	assert_eq!(Dry.ExitCode, 0);

	assert_eq!(Dry.Mode, "DryRun");

	assert_eq!(Dry.CandidateCount, 1);

	assert_eq!(Dry.SelectedCount, 1);

	assert_eq!(Dry.SelectedBytes, 2048);

	assert_eq!(Dry.Removed, 0);

	assert!(Older.exists());

	assert!(Newer.exists());

	assert!(!Target.join(Trash_Directory).exists());

	let Applied = Run_Quiet(&Root, &Quiet_Options(Scope::Incremental, true));

	assert_eq!(Applied.ExitCode, 0);

	assert_eq!(Applied.Mode, "Apply");

	assert_eq!(Applied.Removed, 1);

	assert_eq!(Applied.RemovedBytes, 2048);

	assert_eq!(Applied.Failed, 0);

	assert!(!Older.exists());

	assert!(Newer.exists());

	assert!(!Target.join(Trash_Directory).exists());

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn KeepKeepsNewestPerCratePerProfile() {
	let Root = TempDirectory("keep");

	let Target = Root.join("Target");

	let Debug = Target.join("debug").join("incremental");

	let Release = Target.join("release").join("incremental");

	let DebugMountainOld =
		Create_Session(&Debug, "LibraryMountain-aaaaaaaa-debug", 1000);

	Tick();

	let DebugMountainMiddle =
		Create_Session(&Debug, "LibraryMountain-bbbbbbbb-debug", 1000);

	Tick();

	let DebugMountainNewest =
		Create_Session(&Debug, "LibraryMountain-cccccccc-debug", 1000);

	let DebugRestOld =
		Create_Session(&Debug, "LibraryRest-aaaaaaaa-debug", 1000);

	Tick();

	let DebugRestNewest =
		Create_Session(&Debug, "LibraryRest-bbbbbbbb-debug", 1000);

	Tick();

	let ReleaseMountainOld =
		Create_Session(&Release, "LibraryMountain-dddddddd-release", 1000);

	Tick();

	let ReleaseMountainNewest =
		Create_Session(&Release, "LibraryMountain-eeeeeeee-release", 1000);

	let Options =
		Options { Keep: 2, ..Quiet_Options(Scope::Incremental, true) };

	let Report = Run_Quiet(&Root, &Options);

	assert_eq!(Report.ExitCode, 0);

	assert_eq!(Report.Keep, 2);

	// Debug Mountain keeps its newest two; Rest keeps both sessions; release
	// Mountain keeps its newest one.
	assert!(!DebugMountainOld.exists());

	assert!(DebugMountainMiddle.exists());

	assert!(DebugMountainNewest.exists());

	assert!(DebugRestOld.exists());

	assert!(DebugRestNewest.exists());

	assert!(!ReleaseMountainOld.exists());

	assert!(ReleaseMountainNewest.exists());

	assert_eq!(Report.CandidateCount, 2);

	assert_eq!(Report.Removed, 2);

	assert_eq!(Report.Failed, 0);

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn NoTwelveSessionCapRemovesEveryStaleSession() {
	let Root = TempDirectory("nocap");

	let Incremental = Root.join("Target").join("debug").join("incremental");

	let mut Sessions: Vec<PathBuf> = Vec::new();

	for Index in 0..21u32 {
		Sessions.push(Create_Session(
			&Incremental,
			&format!("LibraryMountain-{Index:08x}-debug"),
			64,
		));

		Tick();
	}

	let Report = Run_Quiet(&Root, &Quiet_Options(Scope::Incremental, true));

	assert_eq!(Report.ExitCode, 0);

	assert_eq!(Report.CandidateCount, 20);

	assert_eq!(Report.SelectedCount, 20);

	assert_eq!(Report.Removed, 20);

	assert_eq!(Report.Failed, 0);

	assert!(Sessions.last().cloned().expect("newest session").exists());

	for Session in Sessions.iter().take(20) {
		assert!(
			!Session.exists(),
			"stale session survived: {}",
			Session.display()
		);
	}

	assert_eq!(
		std::fs::read_dir(&Incremental)
			.expect("read incremental")
			.filter_map(Result::ok)
			.count(),
		1
	);

	assert!(!Root.join("Target").join(Trash_Directory).exists());

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn ActiveBuildGuardRefusesWithoutForceAndAllowsWithForce() {
	let Root = TempDirectory("guard");

	let Target = Root.join("Target");

	let Incremental = Target.join("debug").join("incremental");

	let Older =
		Create_Session(&Incremental, "LibraryMountain-aaaaaaaa-debug", 1024);

	Tick();

	let Newer =
		Create_Session(&Incremental, "LibraryMountain-bbbbbbbb-debug", 512);

	let Guarded = Options {
		Apply: true,

		Force: false,

		..Quiet_Options(Scope::Incremental, true)
	};

	let Probe = || vec!["cargo.exe(4242)".to_string()];

	let Report = Run_With_Probe(&Root, &Guarded, &Probe);

	assert!(Report.Refused);

	assert_eq!(Report.ExitCode, 2);

	assert_eq!(Report.ActiveProcesses, vec!["cargo.exe(4242)".to_string()]);

	assert_eq!(Report.CandidateCount, 0);

	assert_eq!(Report.Removed, 0);

	assert!(Older.exists());

	assert!(Newer.exists());

	assert!(!Target.join(Trash_Directory).exists());

	let Forced = Options { Force: true, ..Guarded.clone() };

	let Report = Run_With_Probe(&Root, &Forced, &Probe);

	assert!(!Report.Refused);

	assert_eq!(Report.ExitCode, 0);

	assert_eq!(Report.Removed, 1);

	assert!(!Older.exists());

	assert!(Newer.exists());

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn ActiveBuildGuardRechecksImmediatelyBeforeDeleting() {
	let Root = TempDirectory("recheck");

	let Target = Root.join("Target");

	let Incremental = Target.join("debug").join("incremental");

	let Older =
		Create_Session(&Incremental, "LibraryMountain-aaaaaaaa-debug", 1024);

	Tick();

	let Newer =
		Create_Session(&Incremental, "LibraryMountain-bbbbbbbb-debug", 512);

	let Guarded = Options {
		Apply: true,

		Force: false,

		..Quiet_Options(Scope::Incremental, true)
	};

	let Calls = AtomicUsize::new(0);

	let Probe = || {
		if Calls.fetch_add(1, Ordering::SeqCst) == 0 {
			Vec::<String>::new()
		} else {
			vec!["rustc.exe(99)".to_string()]
		}
	};

	let Report = Run_With_Probe(&Root, &Guarded, &Probe);

	assert!(Report.Refused);

	assert_eq!(Report.ExitCode, 2);

	assert!(Report.ActiveProcesses.contains(&"rustc.exe(99)".to_string()));

	assert!(Older.exists());

	assert!(Newer.exists());

	assert!(!Target.join(Trash_Directory).exists());

	assert!(Calls.load(Ordering::SeqCst) >= 2);

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn ActiveProcessParsingExcludesOwnPID() {
	assert_eq!(
		super::Parse_Windows_Tasklist::Fn(
			concat!(
				"\"cargo.exe\",\"4242\",\"Console\",\"1\",\"10,000 K\"\r\n",
				"\"maintain.exe\",\"100\",\"Console\",\"1\",\"10,000 K\"\r\n",
				"\"Rest.exe\",\"77\",\"Console\",\"1\",\"10,000 K\"\r\n",
				"\"notepad.exe\",\"88\",\"Console\",\"1\",\"10,000 K\"\r\n",
				"\"rustc.exe\",\"99\",\"Console\",\"1\",\"10,000 K\"\r\n"
			),
			100
		),
		vec![
			"cargo.exe(4242)".to_string(),
			"rest.exe(77)".to_string(),
			"rustc.exe(99)".to_string(),
		]
	);
}

#[test]
fn JSONReportIsMachineReadable() {
	let Root = TempDirectory("json");

	let Incremental = Root.join("Target").join("debug").join("incremental");

	let Older =
		Create_Session(&Incremental, "LibraryMountain-aaaaaaaa-debug", 2048);

	Tick();

	let _Newer =
		Create_Session(&Incremental, "LibraryMountain-bbbbbbbb-debug", 512);

	let Options =
		Options { JSON: true, ..Quiet_Options(Scope::Incremental, false) };

	let Report = Run_Quiet(&Root, &Options);

	let Text = Render_JSON(&Report).expect("render json");

	let Value: serde_json::Value =
		serde_json::from_str(&Text).expect("parse json");

	assert_eq!(Value["schema"].as_str(), Some("land.maintain-clean/v1"));

	assert_eq!(Value["operation"].as_str(), Some("Incremental"));

	assert_eq!(Value["mode"].as_str(), Some("DryRun"));

	assert_eq!(Value["candidateCount"].as_u64(), Some(1));

	assert_eq!(Value["selectedCount"].as_u64(), Some(1));

	assert_eq!(Value["removed"].as_u64(), Some(0));

	assert_eq!(Value["exitCode"].as_i64(), Some(0));

	assert!(Value["budgetMet"].is_null());

	assert_eq!(Value["sections"][0]["kind"].as_str(), Some("incremental"));

	assert_eq!(Value["sections"][0]["profile"].as_str(), Some("debug"));

	assert_eq!(
		Value["sections"][0]["candidates"][0]["name"].as_str(),
		Some("LibraryMountain-aaaaaaaa-debug")
	);

	assert_eq!(
		Value["sections"][0]["candidates"][0]["selected"].as_bool(),
		Some(true)
	);

	assert_eq!(
		Value["sections"][0]["candidates"][0]["removed"].as_bool(),
		Some(false)
	);

	assert!(Older.exists());

	let Refused = Options { Apply: true, Force: false, ..Options.clone() };

	let Probe = || vec!["cargo.exe(1)".to_string()];

	let Refused = Run_With_Probe(&Root, &Refused, &Probe);

	let Text = Render_JSON(&Refused).expect("render refused json");

	let Value: serde_json::Value =
		serde_json::from_str(&Text).expect("parse refused json");

	assert_eq!(Value["refused"].as_bool(), Some(true));

	assert_eq!(Value["exitCode"].as_i64(), Some(2));

	assert_eq!(Value["activeProcesses"][0].as_str(), Some("cargo.exe(1)"));

	assert!(Older.exists());

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn ParseBudgetAcceptsBytesAndBinarySuffixes() {
	assert_eq!(Parse_Bytes("1024").expect("bytes"), 1024);

	assert_eq!(Parse_Bytes("2KiB").expect("KiB"), 2048);

	assert_eq!(Parse_Bytes("1.5MiB").expect("MiB"), 1_572_864);

	assert_eq!(Parse_Bytes("1GiB").expect("GiB"), 1_073_741_824);

	assert_eq!(Parse_Bytes(" 64 mib ").expect("spaced MiB"), 64 * 1024 * 1024);

	assert_eq!(Parse_Bytes("0").expect("zero"), 0);

	assert!(Parse_Bytes("").is_err());

	assert!(Parse_Bytes("KiB").is_err());

	assert!(Parse_Bytes("abc").is_err());

	assert!(Parse_Bytes("-1").is_err());
}

#[test]
fn BudgetSelectsLargestCandidatesUntilUnderBudget() {
	let Root = TempDirectory("budget");

	let Target = Root.join("Target");

	let Incremental = Target.join("debug").join("incremental");

	let Artifact = Target.join("debug").join("build").join("artifact.bin");

	Write_File(&Artifact, 8192);

	let StaleSmall =
		Create_Session(&Incremental, "LibraryMountain-bbbbbbbb-debug", 1024);

	Tick();

	let StaleLarge =
		Create_Session(&Incremental, "LibraryMountain-aaaaaaaa-debug", 4096);

	Tick();

	let Kept =
		Create_Session(&Incremental, "LibraryMountain-ffffffff-debug", 512);

	let Dry = Options {
		Budget: Some(10240),

		..Quiet_Options(Scope::Incremental, false)
	};

	let Report = Run_Quiet(&Root, &Dry);

	// Total = 8192 + 1024 + 4096 + 512 = 13824. Removing the largest stale
	// session (4096) projects 9728, under the 10240 budget; the 1024 stale
	// session is left alone.
	assert_eq!(Report.ExitCode, 0);

	assert_eq!(Report.TotalBytes, Some(13824));

	assert_eq!(Report.BudgetBytes, Some(10240));

	assert_eq!(Report.CandidateCount, 2);

	assert_eq!(Report.CandidateBytes, 5120);

	assert_eq!(Report.SelectedCount, 1);

	assert_eq!(Report.SelectedBytes, 4096);

	assert_eq!(Report.ProjectedBytes, Some(9728));

	assert_eq!(Report.BudgetMet, Some(true));

	assert_eq!(
		Report.Sections[0].Candidates[0].Name,
		"LibraryMountain-aaaaaaaa-debug"
	);

	assert!(Report.Sections[0].Candidates[0].Selected);

	assert!(!Report.Sections[0].Candidates[1].Selected);

	assert!(StaleLarge.exists());

	assert!(StaleSmall.exists());

	let Applied = Options { Apply: true, ..Dry.clone() };

	let Report = Run_Quiet(&Root, &Applied);

	assert_eq!(Report.ExitCode, 0);

	assert_eq!(Report.Removed, 1);

	assert_eq!(Report.RemovedBytes, 4096);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Report.ProjectedBytes, Some(9728));

	assert_eq!(Report.BudgetMet, Some(true));

	assert!(!StaleLarge.exists());

	assert!(StaleSmall.exists());

	assert!(Kept.exists());

	assert!(Artifact.exists());

	// Budget 1000 cannot be met: the only remaining stale session is removed
	// and the report says the projected footprint still exceeds the budget.
	let Unmet = Options { Apply: true, Budget: Some(1000), ..Dry.clone() };

	let Report = Run_Quiet(&Root, &Unmet);

	assert_eq!(Report.ExitCode, 0);

	assert_eq!(Report.SelectedCount, 1);

	assert_eq!(Report.Removed, 1);

	assert_eq!(Report.ProjectedBytes, Some(8704));

	assert_eq!(Report.BudgetMet, Some(false));

	assert!(Report.Message.contains("budget not met"));

	assert!(!StaleSmall.exists());

	assert!(Kept.exists());

	assert!(Artifact.exists());

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn TempAndCacheScopesCleanOnlyTheirOwnEntries() {
	let Root = TempDirectory("temp-cache");

	let Target = Root.join("Target");

	let Temp = Target.join("tmp");

	let JunkFile = Temp.join("rustc-temp.bin");

	let JunkDirectory = Temp.join("nested").join("junk.bin");

	Write_File(&JunkFile, 2048);

	Write_File(&JunkDirectory, 1024);

	let Artifact = Target.join("debug").join("build").join("keep.bin");

	Write_File(&Artifact, 4096);

	let CacheFile =
		Target.join("build-reactor").join("frontend-cache").join("cache.bin");

	Write_File(&CacheFile, 2048);

	let Session = Create_Session(
		&Target.join("debug").join("incremental"),
		"LibraryMountain-aaaaaaaa-debug",
		1024,
	);

	let Dry = Run_Quiet(&Root, &Quiet_Options(Scope::Temp, false));

	assert_eq!(Dry.ExitCode, 0);

	assert_eq!(Dry.CandidateCount, 2);

	assert_eq!(Dry.SelectedBytes, 3072);

	assert_eq!(Dry.Removed, 0);

	assert!(JunkFile.exists());

	assert!(JunkDirectory.exists());

	let Applied = Run_Quiet(&Root, &Quiet_Options(Scope::Temp, true));

	assert_eq!(Applied.ExitCode, 0);

	assert_eq!(Applied.Removed, 2);

	assert_eq!(Applied.RemovedBytes, 3072);

	assert!(!JunkFile.exists());

	assert!(!JunkDirectory.exists());

	assert!(Temp.is_dir());

	assert!(Artifact.exists());

	assert!(CacheFile.exists());

	assert!(Session.exists());

	let Cache = Run_Quiet(&Root, &Quiet_Options(Scope::Cache, true));

	assert_eq!(Cache.ExitCode, 0);

	assert_eq!(Cache.CandidateCount, 1);

	assert_eq!(Cache.Removed, 1);

	assert_eq!(Cache.RemovedBytes, 2048);

	assert!(!Target.join("build-reactor").exists());

	assert!(Artifact.exists());

	assert!(Temp.is_dir());

	assert!(Session.exists());

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn AllScopeCleansIncrementalTempAndCacheTogether() {
	let Root = TempDirectory("all");

	let Target = Root.join("Target");

	let Incremental = Target.join("debug").join("incremental");

	let Older =
		Create_Session(&Incremental, "LibraryMountain-aaaaaaaa-debug", 1024);

	Tick();

	let Newer =
		Create_Session(&Incremental, "LibraryMountain-bbbbbbbb-debug", 512);

	let Junk = Target.join("tmp").join("junk.bin");

	Write_File(&Junk, 2048);

	Write_File(
		&Target.join("build-reactor").join("bundle-cache").join("cache.bin"),
		2048,
	);

	let Artifact = Target.join("debug").join("build").join("keep.bin");

	Write_File(&Artifact, 4096);

	let Report = Run_Quiet(&Root, &Quiet_Options(Scope::All, true));

	assert_eq!(Report.ExitCode, 0);

	assert_eq!(Report.Operation, "All");

	assert_eq!(Report.CandidateCount, 3);

	assert_eq!(Report.SelectedCount, 3);

	assert_eq!(Report.CandidateBytes, 5120);

	assert_eq!(Report.Removed, 3);

	assert!(!Older.exists());

	assert!(Newer.exists());

	assert!(!Junk.exists());

	assert!(Target.join("tmp").is_dir());

	assert!(!Target.join("build-reactor").exists());

	assert!(Artifact.exists());

	assert!(!Target.join(Trash_Directory).exists());

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn ProfileFilterRestrictsIncrementalScopeAndRejectsUnsafeNames() {
	let Root = TempDirectory("profile");

	let Target = Root.join("Target");

	let Debug = Target.join("debug").join("incremental");

	let Release = Target.join("release").join("incremental");

	let DebugOld =
		Create_Session(&Debug, "LibraryMountain-aaaaaaaa-debug", 1024);

	Tick();

	let DebugNew =
		Create_Session(&Debug, "LibraryMountain-bbbbbbbb-debug", 512);

	Tick();

	let ReleaseOld =
		Create_Session(&Release, "LibraryMountain-cccccccc-release", 1024);

	Tick();

	let ReleaseNew =
		Create_Session(&Release, "LibraryMountain-dddddddd-release", 512);

	let DebugOnly = Options {
		Profile: Some("debug".to_string()),

		..Quiet_Options(Scope::Incremental, true)
	};

	let Report = Run_Quiet(&Root, &DebugOnly);

	assert_eq!(Report.ExitCode, 0);

	assert_eq!(Report.Removed, 1);

	assert!(!DebugOld.exists());

	assert!(DebugNew.exists());

	assert!(ReleaseOld.exists());

	assert!(ReleaseNew.exists());

	for Bad in [
		"../debug",
		"debug/../release",
		"",
		".land-clean-trash",
		"debug\\release",
	] {
		let BadOptions = Options {
			Profile: Some(Bad.to_string()),

			Apply: true,

			..Quiet_Options(Scope::Incremental, true)
		};

		let Report = Run_Quiet(&Root, &BadOptions);

		assert_eq!(Report.ExitCode, 1, "profile {Bad:?} must be refused");

		assert!(!Report.Message.is_empty());
	}

	let TempWithProfile = Options {
		Profile: Some("debug".to_string()),

		..Quiet_Options(Scope::Temp, true)
	};

	let Report = Run_Quiet(&Root, &TempWithProfile);

	assert_eq!(Report.ExitCode, 1);

	assert!(Report.Message.contains("--Profile applies only to Incremental"));

	assert!(ReleaseOld.exists());

	let ReleaseOnly = Options {
		Profile: Some("release".to_string()),

		..Quiet_Options(Scope::Incremental, true)
	};

	let Report = Run_Quiet(&Root, &ReleaseOnly);

	assert_eq!(Report.ExitCode, 0);

	assert_eq!(Report.Removed, 1);

	assert!(!ReleaseOld.exists());

	assert!(ReleaseNew.exists());

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn ApplyIsIdempotentAndRetriesLeftoverTrash() {
	let Root = TempDirectory("idempotent");

	let Target = Root.join("Target");

	let Incremental = Target.join("debug").join("incremental");

	let Older =
		Create_Session(&Incremental, "LibraryMountain-aaaaaaaa-debug", 1024);

	Tick();

	let Newer =
		Create_Session(&Incremental, "LibraryMountain-bbbbbbbb-debug", 512);

	Write_File(
		&Target.join(Trash_Directory).join("run-old").join("leftover.bin"),
		512,
	);

	let First = Run_Quiet(&Root, &Quiet_Options(Scope::Incremental, true));

	assert_eq!(First.ExitCode, 0);

	assert_eq!(First.Removed, 1);

	assert!(!Older.exists());

	assert!(Newer.exists());

	assert!(!Target.join(Trash_Directory).exists());

	let Second = Run_Quiet(&Root, &Quiet_Options(Scope::Incremental, true));

	assert_eq!(Second.ExitCode, 0);

	assert_eq!(Second.CandidateCount, 0);

	assert_eq!(Second.Removed, 0);

	assert!(Second.Message.contains("No stale incremental sessions"));

	assert!(Newer.exists());

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn RemoveCandidateRejectsPathOutsideExpectedParent() {
	let Root = TempDirectory("escape");

	let Target = Root.join("Target");

	let Outside = Root.join("outside.bin");

	Write_File(&Outside, 64);

	let Candidate = Candidate {
		Kind: "incremental".to_string(),

		Profile: Some("debug".to_string()),

		Crate: Some("LibraryMountain".to_string()),

		Mode: Some("debug".to_string()),

		Name: "outside.bin".to_string(),

		Bytes: 64,

		MtimeMs: 0,

		Path: Outside.to_string_lossy().to_string(),

		Selected: true,

		Removed: false,

		Parent: Target.join("debug").join("incremental"),

		Full: Outside.clone(),

		IsDirectory: false,
	};

	let RunDir = Target.join(Trash_Directory).join("run-test");

	assert!(super::Remove_Candidate::Fn(&Target, &Candidate, &RunDir, 1).is_err());

	assert!(Outside.exists());

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn SessionPatternSplitsCrateHashAndMode() {
	let Pattern = Hosted::Regex::Compile::Fn(Session_Pattern).expect("regex");

	let Capture =
		Pattern.captures("LibraryMountain-0123abcd-debug").expect("match");

	assert_eq!(&Capture[1], "LibraryMountain");

	assert_eq!(&Capture[2], "0123abcd");

	assert_eq!(&Capture[3], "debug");

	assert!(Pattern.captures("plain-name").is_none());

	let _: &Path = Path::new("Target");
}

#[test]
fn ParallelSizeScanMatchesSequentialDirectoryBytes() {
	let Root = TempDirectory("parallel-size");

	let Target = Root.join("Target");

	let mut Expected: Vec<(String, u64)> = Vec::new();

	let mut Sequence = 0u64;

	for Profile in ["debug", "release"] {
		let Incremental = Target.join(Profile).join("incremental");

		for Crate in ["LibraryMountain", "LibraryRest", "LibraryCocoon"] {
			for Session in 0..3u32 {
				let Name = format!("{Crate}-{Session:08x}-{Profile}");

				let Full = Incremental.join(&Name);

				std::fs::create_dir_all(Full.join("nested").join("deeper"))
					.expect("nested session directories");

				// Sizes differ per session so the byte totals are not
				// symmetric.
				let Root_Bytes = 1024u64 + Sequence * 97;

				let Nested_Bytes = 512u64 + Sequence * 31;

				let Deep_Bytes = 128u64 + Sequence * 13;

				std::fs::write(
					Full.join("session.bin"),
					vec![0u8; Root_Bytes as usize],
				)
				.expect("root file");

				std::fs::write(
					Full.join("nested").join("object.o"),
					vec![0u8; Nested_Bytes as usize],
				)
				.expect("nested file");

				std::fs::write(
					Full.join("nested").join("deeper").join("dep.d"),
					vec![0u8; Deep_Bytes as usize],
				)
				.expect("deep file");

				// The two older sessions of every crate are stale (Keep = 1).
				if Session < 2 {
					Expected
						.push((Name, Root_Bytes + Nested_Bytes + Deep_Bytes));
				}

				Sequence += 1;

				Tick();
			}
		}
	}

	let Report = Run_Quiet(&Root, &Quiet_Options(Scope::Incremental, false));

	assert_eq!(Report.ExitCode, 0);

	assert_eq!(Report.CandidateCount, Expected.len());

	assert_eq!(Report.SelectedCount, Expected.len());

	let Expected_Total: u64 = Expected.iter().map(|Each| Each.1).sum();

	assert_eq!(Report.CandidateBytes, Expected_Total);

	assert_eq!(Report.SelectedBytes, Expected_Total);

	let Sections = &Report.Sections;

	assert_eq!(Sections.len(), 2);

	for Section in Sections {
		for Candidate in &Section.Candidates {
			let Sequential = super::DirBytes::Fn(&Candidate.Full);

			assert_eq!(
				Candidate.Bytes, Sequential,
				"candidate {} bytes must equal the sequential directory sum",
				Candidate.Name
			);

			let Expected_Bytes = Expected
				.iter()
				.find(|Each| Each.0 == Candidate.Name)
				.map(|Each| Each.1)
				.expect("candidate name is expected");

			assert_eq!(Candidate.Bytes, Expected_Bytes);
		}
	}

	assert_eq!(Report.Removed, 0);

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn BuildGcHookIsOffByDefaultAndParsesExplicitModes() {
	assert_eq!(Build_Gc_Mode_From_Value(None), Build_Gc_Mode::Off);

	assert_eq!(Build_Gc_Mode_From_Value(Some("")), Build_Gc_Mode::Off);

	assert_eq!(Build_Gc_Mode_From_Value(Some("off")), Build_Gc_Mode::Off);

	assert_eq!(Build_Gc_Mode_From_Value(Some("0")), Build_Gc_Mode::Off);

	assert_eq!(
		Build_Gc_Mode_From_Value(Some("dry-run")),
		Build_Gc_Mode::DryRun
	);

	assert_eq!(Build_Gc_Mode_From_Value(Some("report")), Build_Gc_Mode::DryRun);

	assert_eq!(Build_Gc_Mode_From_Value(Some("1")), Build_Gc_Mode::Apply);

	assert_eq!(Build_Gc_Mode_From_Value(Some("apply")), Build_Gc_Mode::Apply);

	assert_eq!(
		Build_Gc_Mode_From_Value(Some("unexpected")),
		Build_Gc_Mode::Off
	);
}

#[test]
fn ValidateHooksRefuseEmptyNamesIncompleteRowsAndCountMismatches() {
	assert!(Validate_Options(&Options::default()).is_ok());

	assert!(
		Validate_Options(&Options { Keep: 0, ..Options::default() }).is_err()
	);

	assert!(
		Validate_Options(&Options { Budget: Some(0), ..Options::default() })
			.is_err()
	);

	let Complete = Candidate {
		Kind: String::from("Session"),

		Profile: None,

		Crate: None,

		Mode: None,

		Name: String::from("LibraryMountain-a1b2c3d4-debug"),

		Bytes: 1,

		MtimeMs: 0,

		Path: String::from(
			"Target/debug/incremental/LibraryMountain-a1b2c3d4-debug",
		),

		Selected: true,

		Removed: false,

		Parent: PathBuf::from("Target/debug/incremental"),

		Full: PathBuf::from(
			"Target/debug/incremental/LibraryMountain-a1b2c3d4-debug",
		),

		IsDirectory: true,
	};

	assert!(Validate_Candidate(&Complete).is_ok());

	for (Kind, Name, Path) in [
		(
			"",
			"LibraryMountain-a1b2c3d4-debug",
			"Target/debug/incremental/LibraryMountain-a1b2c3d4-debug",
		),
		(
			"Session",
			"",
			"Target/debug/incremental/LibraryMountain-a1b2c3d4-debug",
		),
		("Session", "LibraryMountain-a1b2c3d4-debug", ""),
	] {
		let Invalid = Candidate {
			Kind: String::from(Kind),

			Name: String::from(Name),

			Path: String::from(Path),
			..Complete.clone()
		};

		assert!(
			Validate_Candidate(&Invalid).is_err(),
			"empty Kind, Name or Path must be refused"
		);
	}

	assert!(
		Validate_Candidate(&Candidate {
			Removed: true,
			Selected: false,
			..Complete
		})
		.is_err()
	);

	assert!(
		Validate_Section_Report(&SectionReport {
			Kind: String::from("Incremental"),
			Path: String::from("Target/debug/incremental"),
			CandidateCount: 1,
			SelectedCount: 1,
			..SectionReport::default()
		})
		.is_ok()
	);

	assert!(
		Validate_Section_Report(&SectionReport {
			Kind: String::new(),
			Path: String::from("Target/debug/incremental"),
			..SectionReport::default()
		})
		.is_err()
	);

	assert!(
		Validate_Section_Report(&SectionReport {
			Kind: String::from("Incremental"),
			Path: String::new(),
			..SectionReport::default()
		})
		.is_err()
	);

	assert!(
		Validate_Section_Report(&SectionReport {
			Kind: String::from("Incremental"),
			Path: String::from("Target/debug/incremental"),
			CandidateCount: 1,
			SelectedCount: 2,
			..SectionReport::default()
		})
		.is_err()
	);
}
