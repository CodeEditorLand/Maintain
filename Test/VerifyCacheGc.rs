//! # VerifyCacheGc: generic verification-ledger GC, invalidation and report-object retention
//!
//! ## Contract
//!
//! - `Validate::Incremental::Prune` heals corrupt markers and report rows whose
//!   report object is missing/corrupt, prunes slots outside `Keep`, bounds each
//!   scanned namespace oldest-first and leaves valid stage markers of other
//!   output classes (for example `gate:<Name>#Outcome` sections) with their
//!   stage owner; it emits one `Maintain.Verify.CachePrune` record and reports
//!   scanned/kept/pruned/corrupt/failed entries, reclaimed bytes, per-namespace
//!   rows and consumed cross-owner invalidations.
//! - `Invalidate` evicts one pass/report slot without touching a section marker,
//!   `Invalidate_Generator` evicts one slot recorded under a stale generator,
//!   `Invalidate_Stage` evicts one verification namespace (every namespace when
//!   empty), and `Cross_Owner_Changed` / `Invalidate_Cross_Owner` invalidate all
//!   verification rows only for Registry/Ownership/WorkspaceTopology/Template/
//!   Configuration/Cargo/.config/land inputs and return zero for unrelated
//!   source changes.
//! - `Hosted::Stage::Cache::Collect_With_Dead` evicts owner-supplied dead rows
//!   through the shared collection policy, and `Collect` retains a verification
//!   report object referenced by a surviving report marker (virtual output row).
//! - `Prune` never records a pass outcome and respects the full/release bypass
//!   scope; a failed `Record` inside `Bypass_Scope` leaves the ledger unchanged.
//! - `Prune_Namespace_Row.Failed` matches intended victims still present after
//!   collection (leased rows), `Test::Cache::Prune_Maintenance` prunes retired
//!   manifest scenarios while keeping active ones, and
//!   `Validate::Certificate::Active_Paths` keeps active certificate rows while
//!   retired certificate paths are pruned.
//! - `MUST` use temporary directories only, serialize environment mutation
//!   through `TestSupport::Serial`, and isolate the cache environment through
//!   `TestSupport::Environment::Cache`.
//!
//! ## Limits
//!
//! - Exercises the ledger manager and GC seams directly; it does not run the
//!   full Validate/Gate/Regenerate/Provenance stage bodies.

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

fn Temp(Label:&str) -> TestSupport::Scratch::Temp::Guard {
	static NEXT:AtomicUsize = AtomicUsize::new(0);

	let Temp = TestSupport::Scratch::Temp::Fn(
		"land-maintain-verify-cache-gc",
		&format!("{Label}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
	);

	std::fs::create_dir_all(Temp.Root.join("Target"))
		.expect("create temporary root");

	Temp
}

fn Identity(
	Namespace:&str,

	Stage:&str,

	Name:&str,

	Generator:&str,
) -> Hosted::Stage::Cache::Identity {
	Incremental::Identity_From_Digests(
		Namespace,
		Stage,
		Name,
		"input-digest",
		"owner-digest",
		Generator,
		"configuration-digest",
	)
	.expect("verification identity")
}

fn Pass(Root:&Path, Stage:&str, Name:&str, Generator:&str) -> bool {
	let Namespace = Incremental::Namespace_For_Stage(Stage);

	let Identity = Identity(&Namespace, Stage, Name, Generator);

	Incremental::Record(Root, &Identity, Stage, Name)
}

fn Names(Root:&Path, Namespace:&str) -> Vec<String> {
	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let mut Out:Vec<String> = Manager
		.Entries()
		.into_iter()
		.filter(|Each| Each.Namespace == Namespace)
		.map(|Each| Each.Name)
		.collect();

	Out.sort();

	Out
}

fn Has_Gate_Section(Root:&Path) -> bool {
	Hosted::Stage::Cache::Manager_Of(Root)
		.Entries()
		.into_iter()
		.any(|Entry| {
			Entry.Namespace == "maintain-gate"
				&& serde_json::from_value::<Hosted::Stage::Cache::Marker>(
					Entry.Payload,
				)
				.ok()
				.is_some_and(|Marker| {
					Marker.Outputs.iter().any(|Output| {
						Output.At == "gate:Catalogue#Outcome"
					})
				})
		})
}

#[test]
fn Prune_Heals_Corrupt_Report_Rows_Prunes_Stale_Keeps_Sections_And_Is_Bounded() {
	let _Serial = Serial::Fn();

	let Temp = Temp("prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(Pass(Root, Incremental::Stage_Validate, "Validator_A", "gen-a"));

	assert!(Pass(Root, Incremental::Stage_Validate, "Validator_Old", "gen-old"));

	assert!(Pass(Root, Incremental::Stage_Gate, "Catalogue", "gen-catalogue"));

	assert!(Pass(Root, Incremental::Stage_Gate, "RemovedGate", "gen-removed"));

	let Section_Identity = Identity(
		"maintain-gate",
		"Maintain.Gate",
		"gate",
		"gen-gate-section",
	);

	let Section_Outputs = vec![Hosted::Stage::Cache::Output {
		At:String::from("gate:Catalogue#Outcome"),

		Digest:Hosted::Digest::Bytes::Fn(b"gate-section"),
	}];

	let Section_Output_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Section_Outputs);

	let Section_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Gate",
		&Section_Identity,
		&Section_Output_Digest,
		Section_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Section_Identity,
		&Section_Marker,
	));

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-validate",
		"Corrupt_Slot",
		"producer-corrupt",
		"source-corrupt",
	)
	.expect("corrupt key");

	assert!(Manager
		.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
		.is_ok());

	let Missing_Name = "Validator_Report_Missing";

	let Missing_Identity = Identity(
		"maintain-validate",
		Incremental::Stage_Validate,
		Missing_Name,
		"gen-report-missing",
	);

	let Missing_Outputs = vec![Hosted::Stage::Cache::Output {
		At:Incremental::Report_At(Incremental::Stage_Validate, Missing_Name),

		Digest:Hosted::Digest::Bytes::Fn(b"missing report bytes"),
	}];

	let Missing_Output_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Missing_Outputs);

	let Missing_Marker = Hosted::Stage::Cache::Marker::New(
		Incremental::Stage_Validate,
		&Missing_Identity,
		&Missing_Output_Digest,
		Missing_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Missing_Identity,
		&Missing_Marker,
	));

	let Kept_Name = "Validator_Report_Kept";

	let Kept_Bytes = b"verified report bytes";

	let Kept_Digest = Hosted::Digest::Bytes::Fn(Kept_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,
		&Kept_Digest,
		Kept_Bytes,
	));

	let Kept_Identity = Identity(
		"maintain-validate",
		Incremental::Stage_Validate,
		Kept_Name,
		"gen-report-kept",
	);

	let Kept_Outputs = vec![Hosted::Stage::Cache::Output {
		At:Incremental::Report_At(Incremental::Stage_Validate, Kept_Name),

		Digest:Kept_Digest.clone(),
	}];

	let Kept_Output_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Kept_Outputs);

	let Kept_Marker = Hosted::Stage::Cache::Marker::New(
		Incremental::Stage_Validate,
		&Kept_Identity,
		&Kept_Output_Digest,
		Kept_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Kept_Identity,
		&Kept_Marker,
	));

	Hosted::Stage::Reset();

	let Active = vec![
		String::from("Validator_A"),
		String::from(Kept_Name),
	];

	let Report = Incremental::Prune(
		Root,
		Incremental::Stage_Validate,
		Some(&Active),
		64,
	);

	assert_eq!(Report.Scanned, 5);

	assert_eq!(Report.Kept, 2);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Corrupt, 2);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Summary().contains("scanned=5 kept=2 pruned=1 corrupt=2 failed=0"));

	let JSON = Report.To_JSON();

	assert_eq!(JSON["schema"], "Land.VerificationCachePrune/1");

	assert_eq!(JSON["scanned"], 5);

	assert_eq!(JSON["kept"], 2);

	assert_eq!(JSON["pruned"], 1);

	assert_eq!(JSON["corrupt"], 2);

	assert_eq!(JSON["failed"], 0);

	assert!(JSON.get("reclaimed_bytes").is_some());

	assert_eq!(
		Names(Root, "maintain-validate"),
		vec![String::from("Validator_A"), String::from(Kept_Name)]
	);

	let Outcomes = Incremental::Outcomes(Root);

	assert!(Outcomes.iter().any(|Each| Each.Name == "Validator_A" && Each.Passed));

	assert!(Outcomes.iter().any(|Each| Each.Name == Kept_Name && Each.Passed));

	assert!(!Outcomes.iter().any(|Each| Each.Name == "Validator_Old"));

	assert!(!Outcomes.iter().any(|Each| Each.Name == Missing_Name));

	assert!(!Outcomes.iter().any(|Each| Each.Name == "Corrupt_Slot"));

	assert!(Hosted::Stage::Cache::Read_Object(&Manager, &Kept_Digest).is_some());

	assert!(Has_Gate_Section(Root));

	let Records = Hosted::Stage::Read();

	assert!(Records.iter().any(|Each| {
		Each.Stage == "Maintain.Verify.CachePrune" && Each.Changed && Each.Success
	}));

	Hosted::Stage::Reset();

	let Gate_Keep = vec![String::from("Catalogue")];

	let Gate_Report = Incremental::Prune(
		Root,
		Incremental::Stage_Gate,
		Some(&Gate_Keep),
		64,
	);

	assert_eq!(Gate_Report.Scanned, 2);

	assert_eq!(Gate_Report.Kept, 1);

	assert_eq!(Gate_Report.Pruned, 1);

	assert_eq!(Gate_Report.Corrupt, 0);

	assert_eq!(Gate_Report.Failed, 0);

	assert!(Has_Gate_Section(Root));

	assert_eq!(
		Names(Root, "maintain-gate"),
		vec![String::from("Catalogue"), String::from("gate")]
	);

	assert!(Pass(Root, Incremental::Stage_Validate, "Generator_Slot", "old-generator"));

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,
			Incremental::Stage_Validate,
			"Generator_Slot",
			"new-generator",
		),
		1
	);

	assert!(Pass(Root, Incremental::Stage_Validate, "Generator_Slot", "new-generator"));

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,
			Incremental::Stage_Validate,
			"Generator_Slot",
			"new-generator",
		),
		0
	);

	assert_eq!(
		Incremental::Invalidate_Generator(Root, "", "Generator_Slot", "x"),
		0
	);

	assert_eq!(
		Incremental::Invalidate_Generator(Root, Incremental::Stage_Validate, "Generator_Slot", ""),
		0
	);

	assert!(Incremental::Outcomes(Root).iter().any(|Each| {
		Each.Name == "Generator_Slot" && Each.Passed
	}));

	assert!(Incremental::Outcomes(Root).iter().any(|Each| Each.Name == "Validator_A"));

	assert_eq!(
		Incremental::Invalidate(Root, Incremental::Stage_Gate, "Catalogue"),
		1
	);

	assert!(Has_Gate_Section(Root));

	assert_eq!(Names(Root, "maintain-gate"), vec![String::from("gate")]);

	assert!(Incremental::Invalidate_Stage(Root, Incremental::Stage_Validate) >= 3);

	assert!(!Incremental::Outcomes(Root).iter().any(|Each| {
		Each.Stage == Incremental::Stage_Validate
	}));

	assert!(Pass(Root, "Maintain.Regenerate", "order-check", "gen-regenerate"));

	assert!(Pass(Root, "Maintain.Provenance.Shard", "foundation", "gen-shard"));

	assert!(Pass(Root, "Maintain.Test", "scenario:demo", "gen-test"));

	assert!(!Incremental::Cross_Owner_Changed(&[String::from("Element/Common/Source/A.ts")]));

	for Path in [
		"Element/Maintain/Configuration/Source/Registry.rs",
		"Element/Maintain/Configuration/Source/Ownership/Contract.rs",
		"Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology.rs",
		"Element/Maintain/Configuration/Source/Template.rs",
		"Cargo.toml",
		".config/land/build.toml",
	] {
		assert!(
			Incremental::Cross_Owner_Changed(&[String::from(Path)]),
			"cross-owner path {Path}"
		);
	}

	assert_eq!(
		Incremental::Invalidate_Cross_Owner(
			Root,
			&[String::from("Element/Common/Source/A.ts")],
		),
		0
	);

	assert!(
		Incremental::Invalidate_Cross_Owner(
			Root,
			&[String::from("Element/Maintain/Configuration/Source/Registry.rs")],
		) >= 1
	);

	assert!(Incremental::Outcomes(Root).is_empty());

	assert!(Names(Root, "maintain-gate").is_empty());

	assert!(!Has_Gate_Section(Root));

	let Other_Key = Hosted::Cache::Key::Key::Of(
		"maintain-provenance",
		"write",
		"producer-provenance",
		"source-provenance",
	)
	.expect("provenance key");

	assert!(Manager
		.Write(&Other_Key, &serde_json::json!({"untouched":true}))
		.is_ok());

	assert!(Pass(Root, Incremental::Stage_Validate, "Cap_A", "gen-cap-a"));

	std::thread::sleep(Duration::from_millis(3));

	assert!(Pass(Root, Incremental::Stage_Validate, "Cap_B", "gen-cap-b"));

	std::thread::sleep(Duration::from_millis(3));

	assert!(Pass(Root, Incremental::Stage_Validate, "Cap_C", "gen-cap-c"));

	assert!(Pass(Root, "Maintain.Test", "scenario:cap-a", "gen-cap-a"));

	std::thread::sleep(Duration::from_millis(3));

	assert!(Pass(Root, "Maintain.Test", "scenario:cap-b", "gen-cap-b"));

	std::thread::sleep(Duration::from_millis(3));

	assert!(Pass(Root, "Maintain.Test", "scenario:cap-c", "gen-cap-c"));

	let Bounded = Incremental::Prune(Root, "", None, 2);

	assert_eq!(Bounded.Scanned, 6);

	assert_eq!(Bounded.Kept, 4);

	assert_eq!(Bounded.Pruned, 2);

	assert_eq!(Bounded.Corrupt, 0);

	assert_eq!(Bounded.Failed, 0);

	assert_eq!(
		Names(Root, "maintain-validate"),
		vec![String::from("Cap_B"), String::from("Cap_C")]
	);

	assert_eq!(
		Names(Root, "maintain-test"),
		vec![String::from("scenario:cap-b"), String::from("scenario:cap-c")]
	);

	assert_eq!(Names(Root, "maintain-provenance"), vec![String::from("write")]);

	assert_eq!(Incremental::Namespace_For_Stage("TypeScriptValidity"), "maintain-typescript-validity");

	assert_eq!(Incremental::Namespace_For_Stage("Maintain.Test"), "maintain-test");

	assert!(Incremental::Is_Verification_Namespace("maintain-test"));

	assert!(!Incremental::Is_Verification_Namespace("maintain-provenance"));

	assert_eq!(Incremental::Maximum_Entries, 4096);

	assert!(Incremental::Verification_Namespaces.contains(&"maintain-test"));

	assert!(!Incremental::Cross_Owner_Prefixes.is_empty());
}

#[test]
fn Stage_Cache_Collect_With_Dead_And_Virtual_Report_Retention_Work() {
	let _Serial = Serial::Fn();

	let Temp = Temp("stage-cache");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Bytes = b"retained verification report bytes";

	let Digest = Hosted::Digest::Bytes::Fn(Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(&Manager, &Digest, Bytes));

	let Report_Identity = Identity(
		"maintain-validate",
		Incremental::Stage_Validate,
		"Retained_Report",
		"gen-retained",
	);

	let Outputs = vec![Hosted::Stage::Cache::Output {
		At:Incremental::Report_At(Incremental::Stage_Validate, "Retained_Report"),

		Digest:Digest.clone(),
	}];

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		Incremental::Stage_Validate,
		&Report_Identity,
		&Output_Digest,
		Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Report_Identity,
		&Marker,
	));

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Digest).is_some(),
		"report object must survive Record collection"
	);

	let _ = Hosted::Stage::Cache::Collect(&Manager, None);

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Digest).is_some(),
		"report object must survive Collect while marker lives"
	);

	assert!(Pass(Root, Incremental::Stage_Validate, "Dead_Row", "gen-dead"));

	assert!(Pass(Root, Incremental::Stage_Validate, "Live_Row", "gen-live"));

	let Dead = |Entry:&Hosted::Cache::Entry::Entry| Entry.Name == "Dead_Row";

	let Dead_Report = Hosted::Stage::Cache::Collect_With_Dead(&Manager, None, &Dead);

	assert_eq!(Dead_Report.Dead, 1);

	let Remaining = Names(Root, "maintain-validate");

	assert!(!Remaining.iter().any(|Each| Each == "Dead_Row"));

	assert!(Remaining.iter().any(|Each| Each == "Live_Row"));

	assert!(Remaining.iter().any(|Each| Each == "Retained_Report"));

	assert!(Hosted::Stage::Cache::Read_Object(&Manager, &Digest).is_some());

	assert!(Pass(Root, Incremental::Stage_Validate, "Extra_Dead", "gen-extra-dead"));

	assert!(Pass(Root, Incremental::Stage_Validate, "Extra_Live", "gen-extra-live"));

	let Extra = |Entry:&Hosted::Cache::Entry::Entry| Entry.Name == "Extra_Dead";

	let Extra_Ref:&dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Extra;

	Hosted::Stage::Reset();

	let Extra_Report = Incremental::Prune_With_Dead(
		Root,
		Incremental::Stage_Validate,
		None,
		64,
		Some(Extra_Ref),
	);

	assert!(Extra_Report.Pruned >= 1);

	assert_eq!(Extra_Report.Failed, 0);

	let Remaining = Names(Root, "maintain-validate");

	assert!(!Remaining.iter().any(|Each| Each == "Extra_Dead"));

	assert!(Remaining.iter().any(|Each| Each == "Extra_Live"));

	let Records = Hosted::Stage::Read();

	assert_eq!(
		Records
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),
		1
	);

	let Before = Incremental::Outcomes(Root).len();

	let _ = Incremental::Prune(Root, Incremental::Stage_Validate, None, 64);

	assert_eq!(Incremental::Outcomes(Root).len(), Before);

	let _Bypass = Incremental::Bypass_Scope::Enter();

	assert!(Incremental::Bypass_Active());

	assert!(!Pass(Root, Incremental::Stage_Validate, "Bypass_Row", "gen-bypass"));

	assert!(!Incremental::Outcomes(Root).iter().any(|Each| Each.Name == "Bypass_Row"));

	drop(_Bypass);

	assert!(!Incremental::Bypass_Active());

	assert!(Pass(Root, Incremental::Stage_Validate, "After_Bypass", "gen-after"));
}

#[test]
fn Prune_Reports_Per_Namespace_Failed_Evictions() {
	let _Serial = Serial::Fn();

	let Temp = Temp("failed-metrics");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	assert!(Pass(Root, Incremental::Stage_Validate, "Leased_Row", "gen-leased"));

	assert!(Pass(Root, Incremental::Stage_Validate, "Removable_Row", "gen-removable"));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Leased_Entry = Manager
		.Entries()
		.into_iter()
		.find(|Each| {
			Each.Namespace == "maintain-validate" && Each.Name == "Leased_Row"
		})
		.expect("leased entry");

	let Leased_Key = Leased_Entry.Key().expect("leased key");

	let Lease = Manager.Lease(&Leased_Key).expect("lease guard");

	let Keep = vec![String::from("Keep_Only")];

	let Report = Incremental::Prune(
		Root,
		Incremental::Stage_Validate,
		Some(&Keep),
		64,
	);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Report.Failed, 1);

	let Namespace_Row = Report
		.Namespaces
		.iter()
		.find(|Each| Each.Namespace == "maintain-validate")
		.expect("namespace row");

	assert_eq!(Namespace_Row.Scanned, 2);

	assert_eq!(Namespace_Row.Pruned, 2);

	assert_eq!(Namespace_Row.Failed, 1);

	assert!(Report.To_JSON()["namespaces"]
		.as_array()
		.is_some_and(|Rows| Rows.iter().any(|Row| {
			Row["namespace"] == "maintain-validate" && Row["failed"] == 1
		})));

	assert!(Names(Root, "maintain-validate")
		.iter()
		.any(|Each| Each == "Leased_Row"));

	assert!(!Names(Root, "maintain-validate")
		.iter()
		.any(|Each| Each == "Removable_Row"));

	drop(Lease);

	let Retry = Incremental::Prune(
		Root,
		Incremental::Stage_Validate,
		Some(&Keep),
		64,
	);

	assert_eq!(Retry.Failed, 0);

	assert!(!Names(Root, "maintain-validate")
		.iter()
		.any(|Each| Each == "Leased_Row"));
}

#[test]
fn Scenario_Manifest_And_Certificate_Manifest_Keep_Active_Prune_Retired() {
	let _Serial = Serial::Fn();

	let Temp = Temp("manifests");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	assert!(Pass(Root, "Maintain.Test", "scenario:runner-selftest", "gen-selftest"));

	assert!(Pass(Root, "Maintain.Test", "scenario:retired-scenario", "gen-retired"));

	assert!(Pass(Root, "Maintain.Test", "scenario:custom-adhoc", "gen-adhoc"));

	assert!(Pass(Root, "Maintain.Test", "scenario:repo-scenario", "gen-repo"));

	Scratch::Write::Fn(Root, "Element/Common/Source/A.ts", "export const a = 1;\n");

	assert!(Pass(Root, "Maintain.Test", "ts:Element/Common/Source/A.ts", "gen-ts"));

	Scratch::Write::Fn(
		Root,
		"Element/Maintain/Configuration/Source/Performance/Scenario/Repo.toml",
		"Schema = \"land.scenario-runner.scenario/1\"\nID = \"repo-scenario\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n",
	);

	let Adhoc_Prune = LibraryMaintain::Test::Cache::Prune(
		Root,
		"Maintain.Test",
		None,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Adhoc_Prune.Failed, 0);

	assert!(Names(Root, "maintain-test")
		.iter()
		.any(|Each| Each == "scenario:custom-adhoc"));

	let Maintained = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Maintained.Failed, 0);

	let Test_Names = Names(Root, "maintain-test");

	assert!(Test_Names.iter().any(|Each| Each == "scenario:runner-selftest"));

	assert!(Test_Names.iter().any(|Each| Each == "scenario:repo-scenario"));

	assert!(Test_Names.iter().any(|Each| Each == "ts:Element/Common/Source/A.ts"));

	assert!(!Test_Names.iter().any(|Each| Each == "scenario:retired-scenario"));

	assert!(!Test_Names.iter().any(|Each| Each == "scenario:custom-adhoc"));

	std::fs::remove_file(
		Root.join("Element/Maintain/Configuration/Source/Performance/Scenario/Repo.toml"),
	)
	.expect("remove repo scenario");

	let After_Removal = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(After_Removal.Pruned >= 1);

	assert!(!Names(Root, "maintain-test")
		.iter()
		.any(|Each| Each == "scenario:repo-scenario"));

	let Active_Certificates = LibraryMaintain::Validate::Certificate::Active_Paths();

	assert!(!Active_Certificates.is_empty());

	assert!(Active_Certificates
		.windows(2)
		.all(|Each| Each[0] < Each[1]));

	let Active_Certificate = Active_Certificates[0].clone();

	assert!(Pass(
		Root,
		"Maintain.Validate.Certificate",
		&Active_Certificate,
		"gen-active-cert",
	));

	assert!(Pass(
		Root,
		"Maintain.Validate.Certificate",
		"Removed/Certificate.json",
		"gen-removed-cert",
	));

	assert!(!LibraryMaintain::Validate::Certificate::Removed(
		&Active_Certificate,
		&Active_Certificates,
	));

	assert!(LibraryMaintain::Validate::Certificate::Removed(
		"Removed/Certificate.json",
		&Active_Certificates,
	));

	let Certificate_Prune = LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
		Root,
		Incremental::Gate_Owned_Namespaces,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Certificate_Prune.Failed, 0);

	let Certificate_Names = Names(Root, "maintain-validate-certificate");

	assert!(Certificate_Names.iter().any(|Each| Each == &Active_Certificate));

	assert!(!Certificate_Names
		.iter()
		.any(|Each| Each == "Removed/Certificate.json"));
}

use std::{
	path::Path,
	sync::atomic::{AtomicUsize, Ordering},
	time::Duration,
};

use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};