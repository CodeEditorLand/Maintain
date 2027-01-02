//! # LibraryMaintain::Test::Derivation::TestBuildContract: authored test-build contract domain
//!
//! ## Contract
//!
//! - `TestBuildContract_Derives_Real_Contract_And_Reuses`: the
//!   `Maintain.TestBuildContract` domain validates the authored repository
//!   contract (Rest's staged harness list against the Sky harness directory,
//!   the root test-only devDependency pins and runner scripts, the declarative
//!   applicability overlay, and the Maintain/Rest default roots and harness
//!   directory), stamps a canonical build-only `Land.Certificate/1` envelope
//!   with five invariants, verifies and freshens against the tree, is
//!   registered in the catalog with a no-op build-only repository check, and
//!   memoizes on the second call.
//! - `TestBuildContract_Rejects_Drifted_Scratch_Tree`: a scratch tree (OS temp
//!   directory only, never the repository) proves each contract family reports
//!   its deterministic problem: a missing harness asset fails
//!   `HarnessAssetsComplete`, a drifted dependency pin, an unknown
//!   applicability class, an unstaged harness asset and a drifted default root
//!   each fail the derivation; a valid scratch tree emits its build-only
//!   certificate write-if-changed, verifies and freshens, and a second emit is
//!   a no-op.
//!
//! ## Limits
//!
//! - No test writes repository artifacts; the scratch tree lives under the OS
//!   temp directory and is removed at the end. The real-tree case reads the
//!   committed contract sources only and runs no build, Rest or runner.
//! - The domain attests authored contract sources, not staged build outputs or
//!   test results.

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

use std::path::{Path, PathBuf};

use Hosted::Derivation::{Cache, Machine};
use LibraryMaintain::Derivation::{Catalog, TestBuild};

fn root() -> PathBuf { TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR")) }

fn Write_File(Path: &Path, Text: &str) {
	let Parent = Path.parent().expect("fixture parent");

	let Name = Path.file_name().expect("file name").to_string_lossy();

	TestSupport::Scratch::Write::Fn(Parent, &Name, Text);
}

fn Copy_Tree(From: &Path, To: &Path) {
	std::fs::create_dir_all(To).expect("fixture directory");

	for Entry in std::fs::read_dir(From).expect("fixture entries") {
		let Entry = Entry.expect("fixture entry");

		let Source = Entry.path();

		let Target = To.join(Entry.file_name());

		if Source.is_dir() {
			Copy_Tree(&Source, &Target);
		} else {
			std::fs::copy(&Source, &Target).expect("fixture copy");
		}
	}
}

#[test]
fn TestBuildContract_Derives_Real_Contract_And_Reuses() {
	let Root = root();

	let Input = TestBuild::Input::Struct { Root: Root.clone() };

	let Machine = Machine::New();

	let First = Machine
		.Derive::<TestBuild::Domain::Struct>(&Input)
		.expect("test-build contract derive");

	assert_eq!(First.Cache, Cache::Computed);

	assert!(First.Value.Ok(), "problems: {:?}", First.Value.Problems);

	assert_eq!(First.Value.Harness_Files, TestBuild::Required_Harness::Const.len());

	assert_eq!(
		First.Value.Harness_Vendor_Files,
		TestBuild::Required_Harness::Const
			.iter()
			.filter(|Each| Each.starts_with("vendor/"))
			.count()
	);

	assert_eq!(
		First.Value.Test_Dev_Dependencies,
		TestBuild::Test_Dev_Dependencies::Const.len()
	);

	assert_eq!(First.Value.Test_Scripts, TestBuild::Test_Scripts::Const.len());

	assert_eq!(First.Value.Test_Scripts, 10);

	assert!(
		First.Value.Applicability_Rules >= 8,
		"rules: {}",
		First.Value.Applicability_Rules
	);

	assert!(
		First.Value.Applicability_Titles >= 85,
		"titles: {}",
		First.Value.Applicability_Titles
	);

	assert!(
		First.Value.Test_Programs >= 7,
		"test programs: {}",
		First.Value.Test_Programs
	);

	assert_eq!(First.Certificate.Schema, "Land.Certificate/1");

	assert_eq!(First.Certificate.Machine, Hosted::Derivation::MachineVersion);

	assert_eq!(First.Certificate.Domain, "Maintain.TestBuildContract");

	assert_eq!(First.Certificate.Generator, "Maintain TestBuildContract");

	assert_eq!(First.Certificate.Version, "test-build-contract/1");

	assert_eq!(First.Certificate.Policy, "BuildOnly");

	assert_eq!(First.Certificate.Regen, TestBuild::Regen_Command::Const);

	assert_eq!(First.Certificate.Input, First.Key);

	assert_eq!(First.Certificate.Key, First.Key);

	assert!(First.Certificate.Dependencies.is_empty());

	assert_eq!(First.Certificate.Inputs.len(), TestBuild::Inputs::Const.len());

	assert_eq!(
		First.Certificate.Inputs[0].Path,
		TestBuild::Harness_Manifest_Relative::Const
	);

	assert_eq!(First.Certificate.Inputs[0].Kind, "File");

	assert_eq!(
		First.Certificate.Inputs[5].Path,
		TestBuild::Harness_Dir_Relative::Const
	);

	assert_eq!(First.Certificate.Inputs[5].Kind, "Directory");

	assert!(First.Certificate.Outputs.is_empty());

	assert!(First.Certificate.Findings.is_empty());

	assert!(First.Certificate.Invariants.iter().all(|Each| Each.Ok));

	assert_eq!(First.Certificate.Invariants.len(), 6);

	assert_eq!(
		First
			.Certificate
			.Metadata
			.get("Evidence")
			.and_then(serde_json::Value::as_str),
		Some("AuthoredContractSourcesOnly")
	);

	assert_eq!(
		First
			.Certificate
			.Metadata
			.get("BehaviouralSuitesExecuted")
			.and_then(serde_json::Value::as_bool),
		Some(false)
	);

	assert_eq!(
		First
			.Certificate
			.Metadata
			.get("ApplicabilitySchema")
			.and_then(serde_json::Value::as_str),
		Some("land.test.applicability.v1")
	);

	let Problems = Hosted::Certificate::Verify(&First.Certificate);

	assert!(Problems.is_empty(), "certificate problems: {Problems:?}");

	let Fresh = ::Generator::Provenance::Digest::Certificate::Fresh_Certificate::Fn(
		&First.Certificate,
		&Root,
	);

	assert!(Fresh.is_empty(), "certificate freshness: {Fresh:?}");

	let Entry = Catalog::Find("Maintain.TestBuildContract")
		.expect("registered catalog row");

	assert_eq!(Entry.Version, TestBuild::Domain_Version::Const);

	let Checked = (Entry.Check)(&Machine, &Root).expect("build-only check");

	assert!(
		Checked.is_empty(),
		"build-only row must not require a checked-in artifact: {Checked:?}"
	);

	let Second =
		Machine.Derive::<TestBuild::Domain::Struct>(&Input).expect("cached derive");

	assert_eq!(Second.Cache, Cache::Memory);

	assert_eq!(Second.Key, First.Key);

	assert_eq!(Second.Value, First.Value);

	assert_eq!(Second.Certificate, First.Certificate);
}

#[test]
fn TestBuildContract_Rejects_Drifted_Scratch_Tree() {
	let Root = root();

	let Scratch =
		TestSupport::Scratch::Dir::Fn("maintain-test-build-contract", "tree");

	for Relative in [
		TestBuild::Harness_Manifest_Relative::Const,
		TestBuild::Roots_Source_Relative::Const,
		TestBuild::Test_Axis_Relative::Const,
		TestBuild::Package_Relative::Const,
		TestBuild::Applicability_Relative::Const,
		TestBuild::Upstream_Run_Relative::Const,
		TestBuild::Upstream_Build_Relative::Const,
		TestBuild::Upstream_Oracle_Relative::Const,
		TestBuild::Mountain_Run_Relative::Const,
		TestBuild::Mountain_IPC_Test_Relative::Const,
		TestBuild::Rest_Program_Relative::Const,
		TestBuild::Rest_Program_Source_Relative::Const,
		TestBuild::Mountain_Program_Relative::Const,
		TestBuild::Cocoon_Program_Relative::Const,
	] {
		let Text = std::fs::read_to_string(Root.join(Relative))
			.expect("contract input");

		Write_File(&Scratch.join(Relative), &Text);
	}

	Copy_Tree(
		&Root.join(TestBuild::Harness_Dir_Relative::Const),
		&Scratch.join(TestBuild::Harness_Dir_Relative::Const),
	);

	let Input = TestBuild::Input::Struct { Root: Scratch.clone() };

	let Machine = Machine::New();

	let Baseline =
		Machine.Derive::<TestBuild::Domain::Struct>(&Input).expect("baseline derive");

	assert!(
		Baseline.Value.Ok(),
		"scratch problems: {:?}",
		Baseline.Value.Problems
	);

	let Emitted = Machine.Emit::<TestBuild::Domain::Struct>(&Input).expect("emit");

	assert!(
		Emitted.Emitted.iter().all(|Each| Each.Changed),
		"first emit writes the build-only certificate"
	);

	let Certificate_Path = Scratch.join(TestBuild::Certificate_Relative::Const);

	let First_Text = std::fs::read_to_string(&Certificate_Path)
		.expect("emitted certificate");

	let Parsed =
		Hosted::Certificate::Read(&Scratch, TestBuild::Certificate_Relative::Const)
			.expect("read emitted certificate");

	assert_eq!(Parsed.Schema, Hosted::Certificate::Schema);

	assert_eq!(Parsed.Policy, "BuildOnly");

	let Problems = Hosted::Certificate::Verify(&Parsed);

	assert!(Problems.is_empty(), "certificate problems: {Problems:?}");

	let Fresh =
		::Generator::Provenance::Digest::Certificate::Fresh_Certificate::Fn(&Parsed, &Scratch);

	assert!(Fresh.is_empty(), "certificate freshness: {Fresh:?}");

	assert!(
		Machine
			.Emit::<TestBuild::Domain::Struct>(&Input)
			.expect("re-emit")
			.Emitted
			.iter()
			.all(|Each| !Each.Changed),
		"second emit is write-if-changed no-op"
	);

	assert_eq!(
		std::fs::read_to_string(&Certificate_Path).expect("certificate bytes"),
		First_Text
	);

	// A missing harness asset fails HarnessAssetsComplete.
	let Mocha =
		Scratch.join(TestBuild::Harness_Dir_Relative::Const).join("vendor/mocha.js");

	let Mocha_Bytes = std::fs::read(&Mocha).expect("mocha bytes");

	std::fs::remove_file(&Mocha).expect("remove mocha");

	let Missing = Machine::New()
		.Derive::<TestBuild::Domain::Struct>(&Input)
		.expect("derive missing asset");

	assert!(!Missing.Value.Ok());

	assert!(
		Missing.Value.Problems.iter().any(|Problem| {
			Problem.starts_with("harness-missing-asset: `vendor/mocha.js`")
		}),
		"problems: {:?}",
		Missing.Value.Problems
	);

	assert!(
		Missing
			.Certificate
			.Invariants
			.iter()
			.find(|Each| Each.ID == "HarnessAssetsComplete")
			.is_some_and(|Each| !Each.Ok),
		"HarnessAssetsComplete must fail"
	);

	std::fs::write(&Mocha, &Mocha_Bytes).expect("restore mocha");

	// A drifted test-only dependency pin fails TestDependenciesPinned.
	let Package_Path = Scratch.join(TestBuild::Package_Relative::Const);

	let Original_Package =
		std::fs::read_to_string(&Package_Path).expect("package");

	let mut Package: serde_json::Value =
		serde_json::from_str(&Original_Package).expect("package json");

	Package["devDependencies"]["mocha"] = serde_json::json!("12.0.3");

	Write_File(
		&Package_Path,
		&format!(
			"{}\n",
			serde_json::to_string_pretty(&Package).expect("package pretty")
		),
	);

	let Dependency = Machine::New()
		.Derive::<TestBuild::Domain::Struct>(&Input)
		.expect("derive dependency drift");

	assert!(
		Dependency.Value.Problems.iter().any(|Problem| {
			Problem.starts_with("test-dependency-drift: devDependencies[mocha]")
		}),
		"problems: {:?}",
		Dependency.Value.Problems
	);

	Write_File(&Package_Path, &Original_Package);

	// An unknown applicability class fails ApplicabilityOverlayValid.
	let Overlay_Path = Scratch.join(TestBuild::Applicability_Relative::Const);

	let Original_Overlay =
		std::fs::read_to_string(&Overlay_Path).expect("overlay");

	let mut Overlay: serde_json::Value =
		serde_json::from_str(&Original_Overlay).expect("overlay json");

	Overlay["rules"][0]["class"] = serde_json::json!("blanket-skip");

	Write_File(
		&Overlay_Path,
		&format!(
			"{}\n",
			serde_json::to_string_pretty(&Overlay).expect("overlay pretty")
		),
	);

	let Applicability = Machine::New()
		.Derive::<TestBuild::Domain::Struct>(&Input)
		.expect("derive overlay drift");

	assert!(
		Applicability.Value.Problems.iter().any(|Problem| {
			Problem.starts_with("applicability-rule: ")
				&& Problem.contains("blanket-skip")
		}),
		"problems: {:?}",
		Applicability.Value.Problems
	);

	Write_File(&Overlay_Path, &Original_Overlay);

	// A harness asset present in Sky but not staged by Rest is reported.
	let Harness_Path = Scratch.join(TestBuild::Harness_Manifest_Relative::Const);

	let Original_Harness =
		std::fs::read_to_string(&Harness_Path).expect("harness list");

	let Trimmed =
		Original_Harness.replacen("\"vendor/jschardet.min.js\",", "", 1);

	assert_ne!(Trimmed, Original_Harness);

	Write_File(&Harness_Path, &Trimmed);

	let Unstaged = Machine::New()
		.Derive::<TestBuild::Domain::Struct>(&Input)
		.expect("derive harness list drift");

	assert!(
		Unstaged.Value.Problems.iter().any(|Problem| {
			Problem.starts_with(
				"harness-required-missing: `vendor/jschardet.min.js`",
			)
		}),
		"problems: {:?}",
		Unstaged.Value.Problems
	);

	assert!(
		Unstaged.Value.Problems.iter().any(|Problem| {
			Problem.starts_with("harness-not-staged: `vendor/jschardet.min.js`")
		}),
		"problems: {:?}",
		Unstaged.Value.Problems
	);

	Write_File(&Harness_Path, &Original_Harness);

	// A drifted default root fails DefaultsAligned.
	let Axis_Path = Scratch.join(TestBuild::Test_Axis_Relative::Const);

	let Original_Axis = std::fs::read_to_string(&Axis_Path).expect("test axis");

	let Drifted_Axis = Original_Axis.replacen(
		"\"vs/base/test/common\"",
		"\"vs/other/test/common\"",
		1,
	);

	assert_ne!(Drifted_Axis, Original_Axis);

	Write_File(&Axis_Path, &Drifted_Axis);

	let Defaults = Machine::New()
		.Derive::<TestBuild::Domain::Struct>(&Input)
		.expect("derive default drift");

	assert!(
		Defaults
			.Value
			.Problems
			.iter()
			.any(|Problem| Problem.starts_with("default-roots-drift:")),
		"problems: {:?}",
		Defaults.Value.Problems
	);

	assert!(
		Defaults
			.Certificate
			.Invariants
			.iter()
			.find(|Each| Each.ID == "DefaultsAligned")
			.is_some_and(|Each| !Each.Ok),
		"DefaultsAligned must fail"
	);

	Write_File(&Axis_Path, &Original_Axis);

	// A test program declaring `default: true` fails
	// TestProgramsDefaultOff.
	let Program_Path = Scratch.join(TestBuild::Rest_Program_Relative::Const);

	let Original_Program =
		std::fs::read_to_string(&Program_Path).expect("rest program");

	let mut Program: serde_json::Value =
		serde_json::from_str(&Original_Program).expect("rest program json");

	Program["programs"][0]["default"] = serde_json::json!(true);

	Write_File(
		&Program_Path,
		&format!(
			"{}\n",
			serde_json::to_string_pretty(&Program)
				.expect("rest program pretty")
		),
	);

	let Default_On = Machine::New()
		.Derive::<TestBuild::Domain::Struct>(&Input)
		.expect("derive test program default drift");

	assert!(
		Default_On
			.Value
			.Problems
			.iter()
			.any(|Problem| Problem.starts_with("test-program-default-on:")),
		"problems: {:?}",
		Default_On.Value.Problems
	);

	assert!(
		Default_On
			.Certificate
			.Invariants
			.iter()
			.find(|Each| Each.ID == "TestProgramsDefaultOff")
			.is_some_and(|Each| !Each.Ok),
		"TestProgramsDefaultOff must fail"
	);

	Write_File(&Program_Path, &Original_Program);

	let Restored = Machine::New()
		.Derive::<TestBuild::Domain::Struct>(&Input)
		.expect("restored derive");

	assert!(
		Restored.Value.Ok(),
		"restored problems: {:?}",
		Restored.Value.Problems
	);

	let _ = std::fs::remove_dir_all(&Scratch);
}
