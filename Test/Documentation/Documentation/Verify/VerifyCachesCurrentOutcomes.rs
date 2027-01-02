//! # Test::Documentation::Documentation::Verify::VerifyCachesCurrentOutcomes: VerifyCachesCurrentOutcomes

#[test]
fn VerifyCachesCurrentOutcomes() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Scratch::Fn("documentation-verify-cache");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	Hosted::Stage::Reset();

	let Doc = At.join(Tree::Path).join("doc");

	Header::Fn(&At, &At).expect("policy");

	let Target =
		Scope::Struct { Name: "scratch".to_string(), Directory: At.clone() };

	let Active = Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	fs::write(Doc.join("index.html"), format!("<p>{}</p>", Active))
		.expect("index");

	let Wanted = Policy::Fn(&At).expect("policy text");

	let First = Verify::Identity::Fn(&At, &Target, &Active, &Wanted)
		.expect("first identity");

	assert!(
		!Incremental::Probe(&At, &First, Verify::Stage, "scratch").Is_Hit()
	);

	Verify::Fn(&At, std::slice::from_ref(&Target)).expect("current tree");

	assert!(Incremental::Probe(&At, &First, Verify::Stage, "scratch").Is_Hit());

	let Records: Vec<Hosted::Stage::Record> = Hosted::Stage::Read()
		.into_iter()
		.filter(|Each| Each.Stage == "Maintain.Documentation.Verify.scratch")
		.collect();

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Stages: Records,

			..LibraryMaintain::Performance::Metrics::Sample::Input::Struct::default()
		},
	);

	let Row = Report
		.Stages
		.iter()
		.find(|Each| Each.Stage == "Maintain.Documentation.Verify.scratch")
		.expect("verify metrics row");

	assert_eq!(Row.Runs, 1);

	assert_eq!(Row.Hits, 0);

	assert_eq!(Row.Misses, 1);

	assert_eq!(Row.Uncached, 0);

	assert!(
		Row.Why.iter().any(|Each| Each.Reason == "cold" && Each.Count == 1)
	);

	fs::write(At.join("Extra.rs"), "pub fn extra() {}\n").expect("extra input");

	let Changed_Input = Verify::Identity::Fn(&At, &Target, &Active, &Wanted)
		.expect("changed input identity");

	assert_ne!(First, Changed_Input);

	assert!(
		!Incremental::Probe(&At, &Changed_Input, Verify::Stage, "scratch")
			.Is_Hit()
	);

	Verify::Fn(&At, std::slice::from_ref(&Target))
		.expect("current after input change");

	assert!(
		Incremental::Probe(&At, &Changed_Input, Verify::Stage, "scratch")
			.Is_Hit()
	);

	Verify::Fn(&At, std::slice::from_ref(&Target))
		.expect("warm after input change");

	let Records: Vec<Hosted::Stage::Record> = Hosted::Stage::Read()
		.into_iter()
		.filter(|Each| Each.Stage == "Maintain.Documentation.Verify.scratch")
		.collect();

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Stages: Records,

			..LibraryMaintain::Performance::Metrics::Sample::Input::Struct::default()
		},
	);

	let Row = Report
		.Stages
		.iter()
		.find(|Each| Each.Stage == "Maintain.Documentation.Verify.scratch")
		.expect("verify metrics row");

	assert_eq!(Row.Runs, 3);

	assert_eq!(Row.Hits, 1);

	assert_eq!(Row.Misses, 2);

	assert!(
		Row.Why.iter().any(|Each| Each.Reason == "cold" && Each.Count == 1)
	);

	assert!(
		Row.Why
			.iter()
			.any(|Each| Each.Reason == "input-changed" && Each.Count == 1)
	);

	assert!(
		Row.Why.iter().any(|Each| Each.Reason == "current" && Each.Count == 1)
	);

	let Other_Version =
		Verify::Identity::Fn(&At, &Target, "1.0.0-nightly (other)", &Wanted)
			.expect("other version identity");

	assert_ne!(Changed_Input, Other_Version);

	let Other_Policy =
		Verify::Identity::Fn(&At, &Target, &Active, "/*\n  X-Test: one\n")
			.expect("other policy identity");

	assert_ne!(Changed_Input, Other_Policy);

	fs::write(Doc.join("index.html"), "<p>stale</p>").expect("stale index");

	let Stale = Verify::Identity::Fn(&At, &Target, &Active, &Wanted)
		.expect("stale identity");

	assert!(Verify::Fn(&At, std::slice::from_ref(&Target)).is_err());

	assert!(
		!Incremental::Probe(&At, &Stale, Verify::Stage, "scratch").Is_Hit()
	);

	let Failed = Hosted::Stage::Read()
		.into_iter()
		.rev()
		.find(|Each| Each.Stage == "Maintain.Documentation.Verify.scratch")
		.expect("failed verify record");

	assert!(!Failed.Success);

	assert_eq!(Failed.Cache, Hosted::Stage::Cache_Status::Miss);

	let _ = fs::remove_dir_all(&At);
}

use std::{fs, path::Path};

use ::DocumentationCore::{Header, Policy, Scope, Tree};
use LibraryMaintain::{Documentation::Verify, Validate::Incremental};
