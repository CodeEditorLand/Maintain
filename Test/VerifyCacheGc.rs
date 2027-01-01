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
//! - `Invalidate` evicts one pass/report slot without touching a section
//!   marker, healing undecodable, foreign-schema, empty-output and
//!   Output_Digest- mismatched slot entries; `Invalidate_Generator` does the
//!   same plus evicts one slot recorded under a stale generator or invalid
//!   identity (corrupt shapes are healed regardless of the requested
//!   generator), `Invalidate_Stage` evicts one verification namespace (every
//!   namespace when empty), and `Cross_Owner_Changed` /
//!   `Invalidate_Cross_Owner` invalidate all verification rows only for
//!   Registry/Ownership/WorkspaceTopology/Template/
//!   Configuration/Cargo/.config/land inputs and return zero for unrelated
//!   source changes.
//! - `Hosted::Stage::Cache::Collect_With_Dead` evicts owner-supplied dead rows
//!   through the shared collection policy, and `Collect` retains a verification
//!   report object referenced by a surviving report marker (virtual output
//!   row).
//! - `Prune` never records a pass outcome and respects the full/release bypass
//!   scope; a failed `Record` inside `Bypass_Scope` leaves the ledger
//!   unchanged. `Record_Report` refuses reports with `Error` rows (pass-only
//!   recording) and records passing validator report rows that
//!   `Probe_Report`/`Outcomes` see.
//! - Pool workers inherit an outer full/release bypass through
//!   `Bypass_Scope::Inherit`, so certificate/validator/documentation `Probe`
//!   calls miss and `Record` calls no-op inside the bypass scope.
//! - A marker's recorded `Stage` is part of ledger classification: pass, report
//!   and Scenario cache probes reject a marker whose Stage differs from the
//!   requested stage, so a stage-tampered row cannot be replayed while
//!   Outcomes/Prune classify it under another stage.
//! - `Prune_Namespace_Row.Failed` matches intended victims still present after
//!   collection (leased rows), `Test::Cache::Prune_Maintenance` prunes retired
//!   manifest scenarios while keeping active ones, and
//!   `Validate::Certificate::Active_Paths` keeps active certificate rows while
//!   retired certificate paths are pruned.
//! - Real `Scenario::Cache` two-output pass+report rows are shared ledger
//!   `Outcome_Row`s, retained through `Collect`, pruned when their manifest
//!   definition is removed, healed when their report object is missing or its
//!   payload undecodable, non-pass, failed-summary or names a foreign scenario
//!   (`Scenario::Cache::Decode_Current` requires the report scenario reference
//!   to match `scenario:<ID>`), and healed again by a fresh scenario run;
//!   malformed scenario-slot shapes are corrupt in prune/invalidate; every
//!   declared verification namespace is a valid Hosted cache namespace.
//! - Generic single-output report rows heal missing and hash-corrupt objects
//!   while valid report objects stay; held leases on report rows or corrupt
//!   rows report accurate per-namespace Failed counts and retry after release.
//! - A leased two-output scenario row retains its report object with Failed=1
//!   until release, then prunes and sweeps the object; `Invalidate*` hooks
//!   respect leases, return removed counts and add to pending invalidation only
//!   for actually removed rows.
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

fn Temp(Label: &str) -> TestSupport::Scratch::Temp::Guard {
	static NEXT: AtomicUsize = AtomicUsize::new(0);

	let Temp = TestSupport::Scratch::Temp::Fn(
		"land-maintain-verify-cache-gc",
		&format!("{Label}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
	);

	std::fs::create_dir_all(Temp.Root.join("Target"))
		.expect("create temporary root");

	Temp
}

fn Identity(
	Namespace: &str,

	Stage: &str,

	Name: &str,

	Generator: &str,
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

fn Pass(Root: &Path, Stage: &str, Name: &str, Generator: &str) -> bool {
	let Namespace = Incremental::Namespace_For_Stage(Stage);

	let Identity = Identity(&Namespace, Stage, Name, Generator);

	Incremental::Record(Root, &Identity, Stage, Name)
}

fn Names(Root: &Path, Namespace: &str) -> Vec<String> {
	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let mut Out: Vec<String> = Manager
		.Entries()
		.into_iter()
		.filter(|Each| Each.Namespace == Namespace)
		.map(|Each| Each.Name)
		.collect();

	Out.sort();

	Out
}

fn Has_Gate_Section(Root: &Path) -> bool {
	Hosted::Stage::Cache::Manager_Of(Root).Entries().into_iter().any(|Entry| {
		Entry.Namespace == "maintain-gate"
			&& serde_json::from_value::<Hosted::Stage::Cache::Marker>(
				Entry.Payload,
			)
			.ok()
			.is_some_and(|Marker| {
				Marker
					.Outputs
					.iter()
					.any(|Output| Output.At == "gate:Catalogue#Outcome")
			})
	})
}

#[test]
fn Prune_Heals_Corrupt_Report_Rows_Prunes_Stale_Keeps_Sections_And_Is_Bounded()
{
	let _Serial = Serial::Fn();

	let Temp = Temp("prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(Pass(Root, Incremental::Stage_Validate, "Validator_A", "gen-a"));

	assert!(Pass(
		Root,
		Incremental::Stage_Validate,
		"Validator_Old",
		"gen-old"
	));

	assert!(Pass(Root, Incremental::Stage_Gate, "Catalogue", "gen-catalogue"));

	assert!(Pass(Root, Incremental::Stage_Gate, "RemovedGate", "gen-removed"));

	let Section_Identity =
		Identity("maintain-gate", "Maintain.Gate", "gate", "gen-gate-section");

	let Section_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("gate:Catalogue#Outcome"),

		Digest: Hosted::Digest::Bytes::Fn(b"gate-section"),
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

	assert!(
		Manager
			.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	let Missing_Name = "Validator_Report_Missing";

	let Missing_Identity = Identity(
		"maintain-validate",
		Incremental::Stage_Validate,
		Missing_Name,
		"gen-report-missing",
	);

	let Missing_Outputs = vec![Hosted::Stage::Cache::Output {
		At: Incremental::Report_At(Incremental::Stage_Validate, Missing_Name),

		Digest: Hosted::Digest::Bytes::Fn(b"missing report bytes"),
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
		At: Incremental::Report_At(Incremental::Stage_Validate, Kept_Name),

		Digest: Kept_Digest.clone(),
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

	let Active = vec![String::from("Validator_A"), String::from(Kept_Name)];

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

	assert!(
		Report
			.Summary()
			.contains("scanned=5 kept=2 pruned=1 corrupt=2 failed=0")
	);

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

	assert!(
		Outcomes.iter().any(|Each| Each.Name == "Validator_A" && Each.Passed)
	);

	assert!(Outcomes.iter().any(|Each| Each.Name == Kept_Name && Each.Passed));

	assert!(!Outcomes.iter().any(|Each| Each.Name == "Validator_Old"));

	assert!(!Outcomes.iter().any(|Each| Each.Name == Missing_Name));

	assert!(!Outcomes.iter().any(|Each| Each.Name == "Corrupt_Slot"));

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Kept_Digest).is_some()
	);

	assert!(Has_Gate_Section(Root));

	let Records = Hosted::Stage::Read();

	assert!(Records.iter().any(|Each| {
		Each.Stage == "Maintain.Verify.CachePrune"
			&& Each.Changed
			&& Each.Success
	}));

	Hosted::Stage::Reset();

	let Gate_Keep = vec![String::from("Catalogue")];

	let Gate_Report =
		Incremental::Prune(Root, Incremental::Stage_Gate, Some(&Gate_Keep), 64);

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

	assert!(Pass(
		Root,
		Incremental::Stage_Validate,
		"Generator_Slot",
		"old-generator"
	));

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,
			Incremental::Stage_Validate,
			"Generator_Slot",
			"new-generator",
		),
		1
	);

	assert!(Pass(
		Root,
		Incremental::Stage_Validate,
		"Generator_Slot",
		"new-generator"
	));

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
		Incremental::Invalidate_Generator(
			Root,
			Incremental::Stage_Validate,
			"Generator_Slot",
			""
		),
		0
	);

	assert!(
		Incremental::Outcomes(Root)
			.iter()
			.any(|Each| { Each.Name == "Generator_Slot" && Each.Passed })
	);

	assert!(
		Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "Validator_A")
	);

	assert_eq!(
		Incremental::Invalidate(Root, Incremental::Stage_Gate, "Catalogue"),
		1
	);

	assert!(Has_Gate_Section(Root));

	assert_eq!(Names(Root, "maintain-gate"), vec![String::from("gate")]);

	assert!(
		Incremental::Invalidate_Stage(Root, Incremental::Stage_Validate) >= 3
	);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| { Each.Stage == Incremental::Stage_Validate })
	);

	assert!(Pass(Root, "Maintain.Regenerate", "order-check", "gen-regenerate"));

	assert!(Pass(Root, "Maintain.Provenance.Shard", "foundation", "gen-shard"));

	assert!(Pass(Root, "Maintain.Test", "scenario:demo", "gen-test"));

	assert!(!Incremental::Cross_Owner_Changed(&[String::from(
		"Element/Common/Source/A.ts"
	)]));

	for Path in [
		"Element/Maintain/Configuration/Source/Registry.rs",
		"Element/Maintain/Configuration/Source/Ownership/Contract.rs",
		"Element/Maintain/WorkspaceTopology/Source/Library.rs",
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

			&[String::from(
				"Element/Maintain/Configuration/Source/Registry.rs"
			)],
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

	assert!(
		Manager
			.Write(&Other_Key, &serde_json::json!({"untouched":true}))
			.is_ok()
	);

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

	assert_eq!(
		Incremental::Namespace_For_Stage("TypeScriptValidity"),

		"maintain-typescript-validity"
	);

	assert_eq!(
		Incremental::Namespace_For_Stage("Maintain.Test"),

		"maintain-test"
	);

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
		At: Incremental::Report_At(
			Incremental::Stage_Validate,

			"Retained_Report",
		),

		Digest: Digest.clone(),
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

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| Entry.Name == "Dead_Row";

	let Dead_Report =
		Hosted::Stage::Cache::Collect_With_Dead(&Manager, None, &Dead);

	assert_eq!(Dead_Report.Dead, 1);

	let Remaining = Names(Root, "maintain-validate");

	assert!(!Remaining.iter().any(|Each| Each == "Dead_Row"));

	assert!(Remaining.iter().any(|Each| Each == "Live_Row"));

	assert!(Remaining.iter().any(|Each| Each == "Retained_Report"));

	assert!(Hosted::Stage::Cache::Read_Object(&Manager, &Digest).is_some());

	assert!(Pass(
		Root,

		Incremental::Stage_Validate,

		"Extra_Dead",

		"gen-extra-dead"
	));

	assert!(Pass(
		Root,

		Incremental::Stage_Validate,

		"Extra_Live",

		"gen-extra-live"
	));

	let Extra =
		|Entry: &Hosted::Cache::Entry::Entry| Entry.Name == "Extra_Dead";

	let Extra_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Extra;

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

	assert!(!Pass(
		Root,

		Incremental::Stage_Validate,

		"Bypass_Row",

		"gen-bypass"
	));

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "Bypass_Row")
	);

	drop(_Bypass);

	assert!(!Incremental::Bypass_Active());

	assert!(Pass(
		Root,

		Incremental::Stage_Validate,

		"After_Bypass",

		"gen-after"
	));
}

#[test]
fn Prune_Reports_Per_Namespace_Failed_Evictions() {

	let _Serial = Serial::Fn();

	let Temp = Temp("failed-metrics");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	assert!(Pass(
		Root,

		Incremental::Stage_Validate,

		"Leased_Row",

		"gen-leased"
	));

	assert!(Pass(
		Root,

		Incremental::Stage_Validate,

		"Removable_Row",

		"gen-removable"
	));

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

	Hosted::Stage::Reset();

	let Report =
		Incremental::Prune(Root, Incremental::Stage_Validate, Some(&Keep), 64);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Report.Failed, 1);

	assert_eq!(Report.Kept + Report.Pruned + Report.Corrupt, Report.Scanned);

	assert_eq!(
		Report.Failed,

		Report.Namespaces.iter().map(|Each| Each.Failed).sum::<u64>()
	);

	assert!(Report.Failed <= Report.Pruned + Report.Corrupt);

	assert!(Hosted::Stage::Read().iter().any(|Each| {
		Each.Stage == "Maintain.Verify.CachePrune"
			&& !Each.Success
			&& Each.Changed
	}));

	let Namespace_Row = Report
		.Namespaces
		.iter()
		.find(|Each| Each.Namespace == "maintain-validate")
		.expect("namespace row");

	assert_eq!(Namespace_Row.Scanned, 2);

	assert_eq!(Namespace_Row.Pruned, 2);

	assert_eq!(Namespace_Row.Failed, 1);

	assert!(Report.To_JSON()["namespaces"].as_array().is_some_and(|Rows| {
		Rows.iter().any(|Row| {
			Row["namespace"] == "maintain-validate" && Row["failed"] == 1
		})
	}));

	assert!(
		Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Leased_Row")
	);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Removable_Row")
	);

	drop(Lease);

	let Retry =
		Incremental::Prune(Root, Incremental::Stage_Validate, Some(&Keep), 64);

	assert_eq!(Retry.Failed, 0);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Leased_Row")
	);
}

#[test]
fn Scenario_Manifest_And_Certificate_Manifest_Keep_Active_Prune_Retired() {

	let _Serial = Serial::Fn();

	let Temp = Temp("manifests");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	assert!(Pass(
		Root,

		"Maintain.Test",

		"scenario:runner-selftest",

		"gen-selftest"
	));

	assert!(Pass(
		Root,

		"Maintain.Test",

		"scenario:retired-scenario",

		"gen-retired"
	));

	assert!(Pass(Root, "Maintain.Test", "scenario:custom-adhoc", "gen-adhoc"));

	assert!(Pass(Root, "Maintain.Test", "scenario:repo-scenario", "gen-repo"));

	Scratch::Write::Fn(
		Root,

		"Element/Common/Source/A.ts",

		"export const a = 1;\n",
	);

	assert!(Pass(
		Root,

		"Maintain.Test",

		"ts:Element/Common/Source/A.ts",

		"gen-ts"
	));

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

	assert!(
		Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:custom-adhoc")
	);

	let Maintained = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Maintained.Failed, 0);

	let Test_Names = Names(Root, "maintain-test");

	assert!(Test_Names.iter().any(|Each| Each == "scenario:runner-selftest"));

	assert!(Test_Names.iter().any(|Each| Each == "scenario:repo-scenario"));

	assert!(
		Test_Names.iter().any(|Each| Each == "ts:Element/Common/Source/A.ts")
	);

	assert!(!Test_Names.iter().any(|Each| Each == "scenario:retired-scenario"));

	assert!(!Test_Names.iter().any(|Each| Each == "scenario:custom-adhoc"));

	std::fs::remove_file(Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/Repo.toml",
	))
	.expect("remove repo scenario");

	let After_Removal = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(After_Removal.Pruned >= 1);

	assert!(
		!Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:repo-scenario")
	);

	let Active_Certificates =
		LibraryMaintain::Validate::Certificate::Active_Paths();

	assert!(!Active_Certificates.is_empty());

	assert!(Active_Certificates.windows(2).all(|Each| Each[0] < Each[1]));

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

	let Certificate_Prune =
		LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
			Root,

			Incremental::Gate_Owned_Namespaces,

			LibraryMaintain::Test::Cache::Maximum_Entries,
		);

	assert_eq!(Certificate_Prune.Failed, 0);

	let Certificate_Names = Names(Root, "maintain-validate-certificate");

	assert!(Certificate_Names.iter().any(|Each| Each == &Active_Certificate));

	assert!(
		!Certificate_Names
			.iter()
			.any(|Each| Each == "Removed/Certificate.json")
	);
}

#[test]
fn Last_Prune_And_Invalidated_Snapshots_Track_Pending_Invalidations() {

	let _Serial = Serial::Fn();

	let Temp = Temp("snapshots");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert!(Pass(Root, Incremental::Stage_Validate, "Snapshot_A", "gen-a"));

	assert!(Pass(Root, Incremental::Stage_Validate, "Snapshot_B", "gen-b"));

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(
		Incremental::Invalidate(
			Root,

			Incremental::Stage_Validate,

			"Snapshot_A"
		),

		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 1);

	assert!(Incremental::Last_Prune().is_none());

	let Keep = vec![String::from("Snapshot_B")];

	let Report =
		Incremental::Prune(Root, Incremental::Stage_Validate, Some(&Keep), 64);

	assert_eq!(Report.Invalidated, 1);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(Incremental::Last_Prune().expect("last prune"), Report);

	assert_eq!(
		Incremental::Invalidate_Cross_Owner(
			Root,

			&[String::from("Element/Common/Source/A.ts")],
		),

		0
	);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(
		Incremental::Last_Prune().expect("last prune unchanged"),

		Report
	);

	assert!(
		Incremental::Invalidate_Cross_Owner(
			Root,

			&[String::from(
				"Element/Maintain/Configuration/Source/Registry.rs"
			)],
		) >= 1
	);

	assert_eq!(Incremental::Last_Invalidated(), 1);

	let After = Incremental::Prune(Root, Incremental::Stage_Validate, None, 64);

	assert_eq!(After.Invalidated, 1);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(Incremental::Last_Prune().expect("last prune updated"), After);

	assert!(Pass(Root, Incremental::Stage_Validate, "Snapshot_C", "gen-c"));

	assert_eq!(
		Incremental::Invalidate(
			Root,

			Incremental::Stage_Validate,

			"Snapshot_C"
		),

		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 1);

	Incremental::Clear_Last_Prune();

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(Incremental::Last_Invalidated(), 1);

	Incremental::Reset_Prune_State();

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(Incremental::Last_Invalidated(), 0);
}

#[test]
fn Gate_Prune_Owned_Targets_Gate_Namespaces_And_Maintenance_Except_Excludes_Them()

 {

	let _Serial = Serial::Fn();

	let Temp = Temp("gate-owned");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	assert!(Pass(Root, Incremental::Stage_Gate, "Catalogue", "gen-catalogue"));

	assert!(Pass(
		Root,

		Incremental::Stage_Gate,

		"Catalogue/outcome",

		"gen-catalogue-file"
	));

	assert!(Pass(Root, Incremental::Stage_Gate, "RetiredGate", "gen-retired"));

	assert!(Pass(
		Root,

		"TypeScriptValidity",

		"Element/Common/Source/A.ts",

		"gen-ts"
	));

	assert!(Pass(
		Root,

		"Maintain.Test",

		"scenario:retired-scenario",

		"gen-retired-scenario"
	));

	assert!(Pass(
		Root,

		"Maintain.Validate.Certificate",

		"Removed/Certificate.json",

		"gen-removed-cert"
	));

	let Shard_Names = LibraryMaintain::Validate::Shard::Names();

	let Active_Shard = Shard_Names[0].clone();

	assert!(Pass(
		Root,

		"Maintain.Provenance.Shard",

		&Active_Shard,

		"gen-shard-active"
	));

	assert!(Pass(
		Root,

		"Maintain.Provenance.Shard",

		"Retired",

		"gen-shard-retired"
	));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Gate_Corrupt = Hosted::Cache::Key::Key::Of(
		"maintain-gate",

		"Corrupt_Gate",

		"producer",

		"source",
	)
	.expect("gate corrupt key");

	assert!(
		Manager
			.Write(&Gate_Corrupt, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	let Test_Corrupt = Hosted::Cache::Key::Key::Of(
		"maintain-test",

		"Corrupt_Test",

		"producer",

		"source",
	)
	.expect("test corrupt key");

	assert!(
		Manager
			.Write(&Test_Corrupt, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	let Excluded = LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
		Root,

		Incremental::Gate_Owned_Namespaces,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Excluded.Failed, 0);

	assert!(Excluded.Namespaces.iter().all(|Each| {
		!Incremental::Gate_Owned_Namespaces.contains(&Each.Namespace.as_str())
	}));

	assert!(
		Names(Root, "maintain-gate").iter().any(|Each| Each == "RetiredGate")
	);

	assert!(
		Names(Root, "maintain-gate").iter().any(|Each| Each == "Corrupt_Gate")
	);

	assert!(
		Names(Root, "maintain-typescript-validity")
			.iter()
			.any(|Each| Each == "Element/Common/Source/A.ts")
	);

	let Test_Names = Names(Root, "maintain-test");

	assert!(!Test_Names.iter().any(|Each| Each == "scenario:retired-scenario"));

	assert!(!Test_Names.iter().any(|Each| Each == "Corrupt_Test"));

	assert!(
		!Names(Root, "maintain-validate-certificate")
			.iter()
			.any(|Each| Each == "Removed/Certificate.json")
	);

	assert!(
		Names(Root, "maintain-provenance-shard")
			.iter()
			.any(|Each| Each == &Active_Shard)
	);

	assert!(
		!Names(Root, "maintain-provenance-shard")
			.iter()
			.any(|Each| Each == "Retired")
	);

	Incremental::Reset_Prune_State();

	LibraryMaintain::Gate::Incremental::Prune_Owned(std::path::Path::new(""));

	assert!(Incremental::Last_Prune().is_none());

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		LibraryMaintain::Gate::Incremental::Prune_Owned(Root);
	}

	assert!(Incremental::Last_Prune().is_none());

	assert!(
		Names(Root, "maintain-gate").iter().any(|Each| Each == "RetiredGate")
	);

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	LibraryMaintain::Gate::Incremental::Prune_Owned(Root);

	let Gate_Names = Names(Root, "maintain-gate");

	assert!(Gate_Names.iter().any(|Each| Each == "Catalogue"));

	assert!(Gate_Names.iter().any(|Each| Each == "Catalogue/outcome"));

	assert!(!Gate_Names.iter().any(|Each| Each == "RetiredGate"));

	assert!(!Gate_Names.iter().any(|Each| Each == "Corrupt_Gate"));

	assert!(
		Names(Root, "maintain-typescript-validity")
			.iter()
			.any(|Each| Each == "Element/Common/Source/A.ts")
	);

	let Last = Incremental::Last_Prune().expect("gate prune snapshot");

	assert!(Last.Pruned >= 1);

	assert!(Last.Corrupt >= 1);

	assert!(Last.Namespaces.iter().all(|Each| {
		Incremental::Gate_Owned_Namespaces.contains(&Each.Namespace.as_str())
	}));

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),

		1
	);
}

#[test]
fn Scenario_Two_Output_Rows_Are_Outcomes_Pruned_And_Report_Object_Retained() {

	let _Serial = Serial::Fn();

	let Temp = Temp("scenario-two-output");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Overrides = bbtree::unsync::BBTreeMap::new();

	let Scenario = |ID: &str| {
		format!(
			"Schema = \"land.scenario-runner.scenario/1\"\nID = \"{ID}\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = {{ actual = '{{\"value\":1}}', assertions = '[{{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}}]' }}\n"
		)
	};

	Scratch::Write::Fn(
		Root,

		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoA.toml",

		&Scenario("repo-scenario-a"),
	);

	Scratch::Write::Fn(
		Root,

		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoB.toml",

		&Scenario("repo-scenario-b"),
	);

	for ID in ["repo-scenario-a", "repo-scenario-b"] {
		let Path = Root.join(format!(
			"Element/Maintain/Configuration/Source/Performance/Scenario/{}.toml",

			match ID {
				"repo-scenario-a" => "RepoA",

				_ => "RepoB",
			}
		));

		let Path_Str = Path.to_str().expect("scenario path");

		let Result = ::Scenario::Runner::Run(Root, Path_Str, false, &Overrides)
			.expect("scenario run");

		assert_eq!(Result.Report.Verdict, ::Scenario::Report::Verdict::Pass);
	}

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Scenario_Markers: Vec<(String, Hosted::Stage::Cache::Marker)> = Manager
		.Entries()
		.into_iter()
		.filter_map(|Entry| {
			if Entry.Namespace != "maintain-test"
				|| !Entry.Name.starts_with("scenario:")

			{
				return None;
			}

			let Marker =
				serde_json::from_value::<Hosted::Stage::Cache::Marker>(
					Entry.Payload,
				)
				.ok()?;

			Some((Entry.Name, Marker))
		})
		.collect();

	assert_eq!(Scenario_Markers.len(), 2);

	for (Name, Marker) in &Scenario_Markers {
		assert_eq!(Marker.Outputs.len(), 2);

		assert_eq!(
			Marker.Outputs[0].At,

			Incremental::Pass_Output("Maintain.Test", Name).At
		);

		assert_eq!(Marker.Outputs[1].At, ::Scenario::Cache::Report_At(Name));

		assert!(
			Hosted::Stage::Cache::Read_Object(
				&Manager,

				&Marker.Outputs[1].Digest
			)
			.is_some()
		);
	}

	let Outcomes = Incremental::Outcomes(Root);

	assert!(Outcomes.iter().any(|Each| {
		Each.Stage == "Maintain.Test"
			&& Each.Name == "scenario:repo-scenario-a"
			&& Each.Passed
	}));

	assert!(Outcomes.iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && Each.Passed
	}));

	let Metrics = LibraryMaintain::Performance::Metrics::Build(
		&LibraryMaintain::Performance::Metrics::Sample {
			Stages: Hosted::Stage::Read(),

			Outcomes: Outcomes.clone(),

			..Default::default()
		},
	);

	let Verification = Metrics.Verification.as_ref().expect("verification row");

	assert_eq!(Verification.Outcomes_Scenario, 2);

	let _ = Hosted::Stage::Cache::Collect(&Manager, None);

	for (_, Marker) in &Scenario_Markers {
		assert!(
			Hosted::Stage::Cache::Read_Object(
				&Manager,

				&Marker.Outputs[1].Digest
			)
			.is_some()
		);
	}

	let Active_Prune = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Active_Prune.Failed, 0);

	let Active_Outcomes = Incremental::Outcomes(Root);

	assert!(
		Active_Outcomes
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-a")
	);

	assert!(
		Active_Outcomes
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let A_Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-a"
		})
		.expect("scenario A entry");

	let A_Key = A_Entry.Key().expect("scenario A key");

	let A_Lease = Manager.Lease(&A_Key).expect("scenario A lease");

	std::fs::remove_file(Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoA.toml",
	))
	.expect("remove repo scenario A");

	let Leased_Prune = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(Leased_Prune.Pruned >= 1);

	assert_eq!(Leased_Prune.Failed, 1);

	assert!(
		Leased_Prune.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-test" && Each.Failed == 1
		})
	);

	let Leased_Outcomes = Incremental::Outcomes(Root);

	assert!(
		Leased_Outcomes
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-a")
	);

	assert!(
		Leased_Outcomes
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let A_Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Manager
			.Entries()
			.into_iter()
			.find(|Entry| {
				Entry.Namespace == "maintain-test"
					&& Entry.Name == "scenario:repo-scenario-a"
			})
			.expect("leased scenario A entry")
			.Payload,
	)
	.expect("leased scenario A marker");

	assert!(
		Hosted::Stage::Cache::Read_Object(
			&Manager,

			&A_Marker.Outputs[1].Digest
		)
		.is_some()
	);

	drop(A_Lease);

	let Removed_Prune = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(Removed_Prune.Pruned >= 1);

	assert_eq!(Removed_Prune.Failed, 0);

	let After_Remove = Incremental::Outcomes(Root);

	assert!(
		!After_Remove
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-a")
	);

	assert!(
		After_Remove.iter().any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let Active_Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-b"
		})
		.expect("active scenario entry");

	let Active_Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Active_Entry.Payload,
	)
	.expect("active scenario marker");

	let Report_Path = Hosted::Stage::Cache::Object_Path(
		&Manager,

		&Active_Marker.Outputs[1].Digest,
	)
	.expect("scenario report object path");

	std::fs::remove_file(&Report_Path).expect("remove scenario report object");

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let Healed = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(Healed.Corrupt >= 1);

	assert_eq!(Healed.Failed, 0);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let Invalid_Bytes = b"not a scenario result payload";

	let Invalid_Digest = Hosted::Digest::Bytes::Fn(Invalid_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,

		&Invalid_Digest,

		Invalid_Bytes,
	));

	let Invalid_Identity = Incremental::Identity_From_Digests(
		"maintain-test",

		"Maintain.Test",

		"scenario:repo-scenario-b",

		"input-invalid",

		"owner-invalid",

		"gen-invalid",

		"config-invalid",
	)
	.expect("invalid scenario identity");

	let Invalid_Outputs = vec![
		Incremental::Pass_Output("Maintain.Test", "scenario:repo-scenario-b"),

		Hosted::Stage::Cache::Output {
			At: ::Scenario::Cache::Report_At("scenario:repo-scenario-b"),

			Digest: Invalid_Digest.clone(),
		},
	];

	let Invalid_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Test",

		&Invalid_Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Invalid_Outputs),

		Invalid_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,

		Root,

		&Invalid_Identity,

		&Invalid_Marker,
	));

	let Invalid_Outcomes = Incremental::Outcomes(Root);

	assert!(Invalid_Outcomes.iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && !Each.Passed
	}));

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let Invalid_Prune = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(Invalid_Prune.Corrupt >= 1);

	assert_eq!(Invalid_Prune.Failed, 0);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let RepoB_Path = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoB.toml",
	);

	let RepoB_Str = RepoB_Path.to_str().expect("repo B path");

	let Healed_Run =
		::Scenario::Runner::Run(Root, RepoB_Str, false, &Overrides)
			.expect("healed scenario run");

	assert_eq!(Healed_Run.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Healed_Outcomes = Incremental::Outcomes(Root);

	assert!(Healed_Outcomes.iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && Each.Passed
	}));

	let Healed_Marker = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-b"
		})
		.expect("healed scenario marker");

	let Healed_Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Healed_Marker.Payload,
	)
	.expect("healed scenario marker decode");

	assert_eq!(Healed_Marker.Outputs.len(), 2);

	assert!(
		Hosted::Stage::Cache::Read_Object(
			&Manager,

			&Healed_Marker.Outputs[1].Digest,
		)
		.is_some()
	);

	let Healed_Generator = Healed_Marker.Generator.clone();

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,

			"Maintain.Test",

			"scenario:repo-scenario-b",

			"stale-generator",
		),

		1
	);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let Rehealed_Run =
		::Scenario::Runner::Run(Root, RepoB_Str, false, &Overrides)
			.expect("rehealed scenario run");

	assert_eq!(Rehealed_Run.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,

			"Maintain.Test",

			"scenario:repo-scenario-b",

			&Healed_Generator,
		),

		0
	);

	assert!(Incremental::Outcomes(Root).iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && Each.Passed
	}));

	let Rehealed_Marker = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-b"
		})
		.expect("rehealed marker entry");

	let Rehealed_Marker =
		serde_json::from_value::<Hosted::Stage::Cache::Marker>(
			Rehealed_Marker.Payload,
		)
		.expect("rehealed marker decode");

	let Original_Bytes = Hosted::Stage::Cache::Read_Object(
		&Manager,

		&Rehealed_Marker.Outputs[1].Digest,
	)
	.expect("rehealed report object");

	let mut Payload: serde_json::Value =
		serde_json::from_slice(&Original_Bytes)
			.expect("rehealed report payload");

	Payload["Report"]["verdict"] = serde_json::json!("FAIL");

	let Failed_Bytes =
		serde_json::to_vec(&Payload).expect("failed scenario report payload");

	let Failed_Digest = Hosted::Digest::Bytes::Fn(&Failed_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,

		&Failed_Digest,

		&Failed_Bytes,
	));

	let Failed_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-test",

		"scenario:repo-scenario-b",

		&Rehealed_Marker.Generator,
	)
	.With_Input(&Rehealed_Marker.Input_Digest)
	.With_Configuration(&Rehealed_Marker.Configuration_Digest);

	let Failed_Outputs = vec![
		Incremental::Pass_Output("Maintain.Test", "scenario:repo-scenario-b"),

		Hosted::Stage::Cache::Output {
			At: ::Scenario::Cache::Report_At("scenario:repo-scenario-b"),

			Digest: Failed_Digest.clone(),
		},
	];

	let Failed_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Test",

		&Failed_Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Failed_Outputs),

		Failed_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,

		Root,

		&Failed_Identity,

		&Failed_Marker,
	));

	let NonPass_Outcomes = Incremental::Outcomes(Root);

	assert!(NonPass_Outcomes.iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && !Each.Passed
	}));

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let NonPass_Prune = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(NonPass_Prune.Corrupt >= 1);

	assert_eq!(NonPass_Prune.Failed, 0);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let Final_Run = ::Scenario::Runner::Run(Root, RepoB_Str, false, &Overrides)
		.expect("final healed scenario run");

	assert_eq!(Final_Run.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	assert!(Incremental::Outcomes(Root).iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && Each.Passed
	}));

	let Final_Marker_Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-b"
		})
		.expect("final marker entry");

	let Final_Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Final_Marker_Entry.Payload,
	)
	.expect("final marker decode");

	let Final_Bytes = Hosted::Stage::Cache::Read_Object(
		&Manager,

		&Final_Marker.Outputs[1].Digest,
	)
	.expect("final report object");

	let mut Final_Payload: serde_json::Value =
		serde_json::from_slice(&Final_Bytes).expect("final report payload");

	Final_Payload["Report"]["summary"]["failed"] = serde_json::json!(1);

	let Inconsistent_Bytes = serde_json::to_vec(&Final_Payload)
		.expect("inconsistent scenario payload");

	let Inconsistent_Digest = Hosted::Digest::Bytes::Fn(&Inconsistent_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,

		&Inconsistent_Digest,

		&Inconsistent_Bytes,
	));

	let Inconsistent_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-test",

		"scenario:repo-scenario-b",

		&Final_Marker.Generator,
	)
	.With_Input(&Final_Marker.Input_Digest)
	.With_Configuration(&Final_Marker.Configuration_Digest);

	let Inconsistent_Outputs = vec![
		Incremental::Pass_Output("Maintain.Test", "scenario:repo-scenario-b"),

		Hosted::Stage::Cache::Output {
			At: ::Scenario::Cache::Report_At("scenario:repo-scenario-b"),

			Digest: Inconsistent_Digest.clone(),
		},
	];

	let Inconsistent_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Test",

		&Inconsistent_Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Inconsistent_Outputs),

		Inconsistent_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,

		Root,

		&Inconsistent_Identity,

		&Inconsistent_Marker,
	));

	let Inconsistent_Outcomes = Incremental::Outcomes(Root);

	assert!(Inconsistent_Outcomes.iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && !Each.Passed
	}));

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let Inconsistent_Prune = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(Inconsistent_Prune.Corrupt >= 1);

	assert_eq!(Inconsistent_Prune.Failed, 0);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	let Invalidate_Run =
		::Scenario::Runner::Run(Root, RepoB_Str, false, &Overrides)
			.expect("invalidate scenario run");

	assert_eq!(
		Invalidate_Run.Report.Verdict,

		::Scenario::Report::Verdict::Pass
	);

	assert_eq!(
		Incremental::Invalidate(
			Root,

			"Maintain.Test",

			"scenario:repo-scenario-b"
		),

		1
	);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-b")
	);

	assert!(
		Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);

	let mut Sorted = Incremental::Verification_Namespaces.to_vec();

	Sorted.sort();

	Sorted.dedup();

	assert_eq!(Sorted.len(), Incremental::Verification_Namespaces.len());

	for Namespace in Incremental::Verification_Namespaces {
		assert!(
			Hosted::Cache::Key::Key::Of(
				*Namespace, "slot", "producer", "source"
			)
			.is_ok(),

			"namespace {Namespace}"
		);
	}

	assert_eq!(
		Incremental::Namespace_For_Stage("Maintain.Validate.Certificate"),

		"maintain-validate-certificate"
	);

	assert_eq!(
		Incremental::Namespace_For_Stage("Maintain.Documentation.Verify"),

		"maintain-documentation-verify"
	);

	assert_eq!(
		Incremental::Namespace_For_Stage("Maintain.Provenance.Shard"),

		"maintain-provenance-shard"
	);
}

#[test]
fn Scenario_Foreign_Report_Payload_Is_Corrupt_And_Healed() {

	let _Serial = Serial::Fn();

	let Temp = Temp("scenario-foreign-payload");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Overrides = bbtree::unsync::BBTreeMap::new();

	let Scenario_Text = "Schema = \"land.scenario-runner.scenario/1\"\nID = \"repo-scenario-foreign\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n";

	Scratch::Write::Fn(
		Root,

		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoForeign.toml",

		Scenario_Text,
	);

	let Path = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoForeign.toml",
	);

	let Path_Str = Path.to_str().expect("scenario path");

	let Run = ::Scenario::Runner::Run(Root, Path_Str, false, &Overrides)
		.expect("scenario run");

	assert_eq!(Run.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Marker = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-foreign"
		})
		.expect("scenario marker entry");

	let Marker =
		serde_json::from_value::<Hosted::Stage::Cache::Marker>(Marker.Payload)
			.expect("scenario marker decode");

	let Original_Bytes =
		Hosted::Stage::Cache::Read_Object(&Manager, &Marker.Outputs[1].Digest)
			.expect("scenario report object");

	assert!(
		::Scenario::Cache::Decode_Current(
			"scenario:repo-scenario-foreign",

			&Original_Bytes,
		)
		.is_some()
	);

	assert!(
		::Scenario::Cache::Decode_Current(
			"scenario:other-scenario",

			&Original_Bytes,
		)
		.is_none()
	);

	let mut Payload: serde_json::Value =
		serde_json::from_slice(&Original_Bytes)
			.expect("scenario report payload");

	Payload["Report"]["scenario"]["id"] =
		serde_json::json!("repo-scenario-other");

	let Foreign_Bytes =
		serde_json::to_vec(&Payload).expect("foreign scenario payload");

	assert!(
		::Scenario::Cache::Decode_Current(
			"scenario:repo-scenario-foreign",

			&Foreign_Bytes,
		)
		.is_none()
	);

	assert!(
		::Scenario::Cache::Decode_Current(
			"scenario:repo-scenario-other",

			&Foreign_Bytes,
		)
		.is_some()
	);

	let Foreign_Digest = Hosted::Digest::Bytes::Fn(&Foreign_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,

		&Foreign_Digest,

		&Foreign_Bytes,
	));

	let Foreign_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-test",

		"scenario:repo-scenario-foreign",

		&Marker.Generator,
	)
	.With_Input(&Marker.Input_Digest)
	.With_Configuration(&Marker.Configuration_Digest);

	let Foreign_Outputs = vec![
		Incremental::Pass_Output(
			"Maintain.Test",

			"scenario:repo-scenario-foreign",
		),

		Hosted::Stage::Cache::Output {
			At: ::Scenario::Cache::Report_At("scenario:repo-scenario-foreign"),

			Digest: Foreign_Digest.clone(),
		},
	];

	let Foreign_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Test",

		&Foreign_Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Foreign_Outputs),

		Foreign_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,

		Root,

		&Foreign_Identity,

		&Foreign_Marker,
	));

	assert!(Incremental::Outcomes(Root).iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-foreign" && !Each.Passed
	}));

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let Pruned = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,

		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(Pruned.Corrupt >= 1);

	assert_eq!(Pruned.Failed, 0);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-foreign")
	);

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Foreign_Digest).is_none()
	);

	let Healed = ::Scenario::Runner::Run(Root, Path_Str, false, &Overrides)
		.expect("healed scenario run");

	assert_eq!(Healed.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	assert_eq!(
		Healed.Report.Scenario.as_ref().map(|Each| Each.ID.as_str()),

		Some("repo-scenario-foreign")
	);

	assert!(Incremental::Outcomes(Root).iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-foreign" && Each.Passed
	}));

	let Healed_Marker = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-foreign"
		})
		.expect("healed scenario marker entry");

	let Healed_Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Healed_Marker.Payload,
	)
	.expect("healed scenario marker decode");

	let Healed_Bytes = Hosted::Stage::Cache::Read_Object(
		&Manager,

		&Healed_Marker.Outputs[1].Digest,
	)
	.expect("healed scenario report object");

	assert!(
		::Scenario::Cache::Decode_Current(
			"scenario:repo-scenario-foreign",

			&Healed_Bytes,
		)
		.is_some()
	);

	assert_ne!(Healed_Marker.Outputs[1].Digest, Foreign_Digest);
}

#[test]
fn Scenario_Leased_Two_Output_Row_Is_Retained_Then_Pruned_With_Object_Swept() {

	let _Serial = Serial::Fn();

	let Temp = Temp("scenario-leased-two-output");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Overrides = bbtree::unsync::BBTreeMap::new();

	let Scenario_Text = "Schema = \"land.scenario-runner.scenario/1\"\nID = \"repo-scenario-leased\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n";

	Scratch::Write::Fn(
		Root,

		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoLeased.toml",

		Scenario_Text,
	);

	let Path = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoLeased.toml",
	);

	let Path_Str = Path.to_str().expect("scenario path");

	let Run = ::Scenario::Runner::Run(Root, Path_Str, false, &Overrides)
		.expect("scenario run");

	assert_eq!(Run.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-leased"
		})
		.expect("scenario marker entry");

	let Key = Entry.Key().expect("scenario marker key");

	let Marker =
		serde_json::from_value::<Hosted::Stage::Cache::Marker>(Entry.Payload)
			.expect("scenario marker decode");

	let Report_Digest = Marker.Outputs[1].Digest.clone();

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Report_Digest).is_some()
	);

	let Lease = Manager.Lease(&Key).expect("scenario slot lease");

	let Keep: Vec<String> = Vec::new();

	let Leased_Prune =
		Incremental::Prune(Root, "Maintain.Test", Some(&Keep), 64);

	assert_eq!(Leased_Prune.Scanned, 1);

	assert_eq!(Leased_Prune.Pruned, 1);

	assert_eq!(Leased_Prune.Corrupt, 0);

	assert_eq!(Leased_Prune.Failed, 1);

	assert!(
		Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:repo-scenario-leased")
	);

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Report_Digest).is_some()
	);

	assert!(Incremental::Outcomes(Root).iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-leased" && Each.Passed
	}));

	drop(Lease);

	let After = Incremental::Prune(Root, "Maintain.Test", Some(&Keep), 64);

	assert_eq!(After.Scanned, 1);

	assert_eq!(After.Pruned, 1);

	assert_eq!(After.Failed, 0);

	assert!(
		!Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:repo-scenario-leased")
	);

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Report_Digest).is_none()
	);

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-leased")
	);
}

#[test]
fn Invalidate_Hooks_Respect_Leases_And_Count_Pending_On_Removal() {

	let _Serial = Serial::Fn();

	let Temp = Temp("invalidate-leases");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	assert!(Pass(Root, Incremental::Stage_Validate, "Lease_A", "gen-lease"));

	assert!(Pass(Root, Incremental::Stage_Validate, "Lease_B", "gen-lease"));

	assert!(Pass(Root, Incremental::Stage_Validate, "Lease_C", "gen-lease"));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-validate" && Entry.Name == "Lease_A"
		})
		.expect("Lease_A entry");

	let Key = Entry.Key().expect("Lease_A key");

	let Lease = Manager.Lease(&Key).expect("Lease_A slot lease");

	assert_eq!(
		Incremental::Invalidate(Root, Incremental::Stage_Validate, "Lease_A"),

		0
	);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert!(
		Names(Root, "maintain-validate").iter().any(|Each| Each == "Lease_A")
	);

	assert_eq!(
		Incremental::Invalidate_Stage(Root, Incremental::Stage_Validate),

		2
	);

	assert_eq!(Incremental::Last_Invalidated(), 2);

	assert_eq!(Names(Root, "maintain-validate"), vec![String::from("Lease_A")]);

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,

			Incremental::Stage_Validate,

			"Lease_A",

			"gen-stale",
		),

		0
	);

	assert_eq!(Incremental::Last_Invalidated(), 2);

	assert!(
		Names(Root, "maintain-validate").iter().any(|Each| Each == "Lease_A")
	);

	drop(Lease);

	assert_eq!(
		Incremental::Invalidate(Root, Incremental::Stage_Validate, "Lease_A"),

		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 3);

	assert!(Names(Root, "maintain-validate").is_empty());

	let Pruned = Incremental::Prune(Root, "", None, 64);

	assert_eq!(Pruned.Invalidated, 3);

	assert_eq!(Incremental::Last_Invalidated(), 0);
}

#[test]
fn Invalidate_And_Invalidate_Generator_Heal_Output_Shape_Corrupt_Slot_Entries()

{

	let _Serial = Serial::Fn();

	let Temp = Temp("invalidate-output-shape-corrupt");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Write_Marker =
		|Name: &str, Producer: &str, Marker: &Hosted::Stage::Cache::Marker| {
			let Key = Hosted::Cache::Key::Key::Of(
				"maintain-validate",

				Name,

				Producer,

				"source-shape",
			)
			.expect("shape key");

			let Value =
				serde_json::to_value(Marker).expect("shape marker value");

			assert!(Manager.Write(&Key, &Value).is_ok());
		};

	let Digest_Identity = Identity(
		"maintain-validate",

		Incremental::Stage_Validate,

		"Digest_Corrupt",

		"gen-shape",
	);

	let Digest_Outputs = vec![Incremental::Pass_Output(
		Incremental::Stage_Validate,

		"Digest_Corrupt",
	)];

	let mut Digest_Marker = Hosted::Stage::Cache::Marker::New(
		Incremental::Stage_Validate,

		&Digest_Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Digest_Outputs),

		Digest_Outputs,
	);

	Digest_Marker.Output_Digest = String::from("tampered-output-digest");

	Write_Marker("Digest_Corrupt", "producer-digest", &Digest_Marker);

	assert_eq!(
		Incremental::Invalidate(
			Root,

			Incremental::Stage_Validate,

			"Digest_Corrupt"
		),

		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 1);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Digest_Corrupt")
	);

	let Empty_Identity = Identity(
		"maintain-validate",

		Incremental::Stage_Validate,

		"Empty_Outputs",

		"gen-shape",
	);

	let Empty_Marker = Hosted::Stage::Cache::Marker::New(
		Incremental::Stage_Validate,

		&Empty_Identity,

		"",

		Vec::new(),
	);

	Write_Marker("Empty_Outputs", "producer-empty", &Empty_Marker);

	assert_eq!(
		Incremental::Invalidate(
			Root,

			Incremental::Stage_Validate,

			"Empty_Outputs"
		),

		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 2);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Empty_Outputs")
	);

	let Generator_Digest_Identity = Identity(
		"maintain-validate",

		Incremental::Stage_Validate,

		"Generator_Digest_Corrupt",

		"gen-shape-match",
	);

	let Generator_Outputs = vec![Incremental::Pass_Output(
		Incremental::Stage_Validate,

		"Generator_Digest_Corrupt",
	)];

	let mut Generator_Marker = Hosted::Stage::Cache::Marker::New(
		Incremental::Stage_Validate,

		&Generator_Digest_Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Generator_Outputs),

		Generator_Outputs,
	);

	Generator_Marker.Output_Digest =
		String::from("tampered-generator-output-digest");

	Write_Marker(
		"Generator_Digest_Corrupt",

		"producer-generator-digest",

		&Generator_Marker,
	);

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,

			Incremental::Stage_Validate,

			"Generator_Digest_Corrupt",

			"gen-shape-match",
		),

		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 3);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Generator_Digest_Corrupt")
	);

	let Generator_Empty_Identity = Identity(
		"maintain-validate",

		Incremental::Stage_Validate,

		"Generator_Empty",

		"gen-shape-empty",
	);

	let Generator_Empty = Hosted::Stage::Cache::Marker::New(
		Incremental::Stage_Validate,

		&Generator_Empty_Identity,

		"",

		Vec::new(),
	);

	Write_Marker(
		"Generator_Empty",

		"producer-generator-empty",

		&Generator_Empty,
	);

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,

			Incremental::Stage_Validate,

			"Generator_Empty",

			"gen-shape-empty",
		),

		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 4);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Generator_Empty")
	);

	let Foreign_Stage_Identity = Identity(
		"maintain-validate",

		Incremental::Stage_Validate,

		"Foreign_Stage_Corrupt",

		"gen-foreign-stage",
	);

	let Foreign_Stage_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Other",

		&Foreign_Stage_Identity,

		"",

		Vec::new(),
	);

	Write_Marker(
		"Foreign_Stage_Corrupt",

		"producer-foreign-stage",

		&Foreign_Stage_Marker,
	);

	assert_eq!(
		Incremental::Invalidate(
			Root,

			Incremental::Stage_Validate,

			"Foreign_Stage_Corrupt"
		),

		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 5);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Foreign_Stage_Corrupt")
	);

	let Section_Identity =
		Identity("maintain-gate", "Maintain.Gate", "gate", "gen-gate-section");

	let Section_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("gate:Catalogue#Outcome"),

		Digest: Hosted::Digest::Bytes::Fn(b"gate-section"),
	}];

	let Section_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Gate",

		&Section_Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Section_Outputs),

		Section_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,

		Root,

		&Section_Identity,

		&Section_Marker,
	));

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,

			Incremental::Stage_Gate,

			"gate",

			"gen-other"
		),

		0
	);

	assert_eq!(Incremental::Last_Invalidated(), 5);

	assert!(Has_Gate_Section(Root));

	let Pruned = Incremental::Prune(Root, "", None, 64);

	assert_eq!(Pruned.Invalidated, 5);

	assert_eq!(Incremental::Last_Invalidated(), 0);
}

#[test]
fn Record_Report_Refuses_Error_Reports_And_Records_Passing_Reports() {

	let _Serial = Serial::Fn();

	let Temp = Temp("record-report-pass-only");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Stage = Incremental::Stage_Validate;

	let Name = "Validator_Report";

	let Namespace = Incremental::Namespace_For_Stage(Stage);

	let Identity = Identity(&Namespace, Stage, Name, "gen-report-guard");

	let mut Error_Report = ::ValidateModel::Report::Report::New(Name);

	Error_Report.Error("check", "error");

	assert!(!Incremental::Record_Report(
		Root,

		&Identity,

		Stage,

		Name,

		&Error_Report,
	));

	assert!(!Incremental::Probe_Report(Root, &Identity, Stage, Name).Is_Hit());

	assert!(!Incremental::Outcomes(Root).iter().any(|Each| Each.Name == Name));

	let mut Passing_Report = ::ValidateModel::Report::Report::New(Name);

	Passing_Report.Pass("check", "ok");

	assert!(Incremental::Record_Report(
		Root,

		&Identity,

		Stage,

		Name,

		&Passing_Report,
	));

	let Probe = Incremental::Probe_Report(Root, &Identity, Stage, Name);

	assert!(Probe.Is_Hit());

	assert_eq!(Incremental::Read_Report(Root, &Probe), Some(Passing_Report));

	assert!(Incremental::Outcomes(Root).iter().any(|Each| {
		Each.Stage == Stage && Each.Name == Name && Each.Passed
	}));
}

#[test]
fn Tampered_Marker_Stage_Is_Rejected_By_Pass_Report_And_Scenario_Probes() {

	let _Serial = Serial::Fn();

	let Temp = Temp("tampered-marker-stage");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Tamper_Stage = |Namespace: &str, Name: &str, Stage: &str| {
		let Entry = Manager
			.Entries()
			.into_iter()
			.find(|Entry| Entry.Namespace == Namespace && Entry.Name == Name)
			.expect("tamper marker entry");

		let Key = Entry.Key().expect("tamper marker key");

		let mut Marker =
			serde_json::from_value::<Hosted::Stage::Cache::Marker>(
				Entry.Payload,
			)
			.expect("tamper marker decode");

		Marker.Stage = Stage.to_string();

		assert!(
			Manager
				.Write(
					&Key,

					&serde_json::to_value(&Marker)
						.expect("tamper marker value")
				)
				.is_ok()
		);
	};

	let Pass_Identity = Identity(
		&Incremental::Namespace_For_Stage(Incremental::Stage_Validate),

		Incremental::Stage_Validate,

		"Stage_Tamper",

		"gen-stage",
	);

	assert!(Pass(
		Root,

		Incremental::Stage_Validate,

		"Stage_Tamper",

		"gen-stage"
	));

	assert!(
		Incremental::Probe(
			Root,

			&Pass_Identity,

			Incremental::Stage_Validate,

			"Stage_Tamper",
		)
		.Is_Hit()
	);

	Tamper_Stage("maintain-validate", "Stage_Tamper", "Maintain.Other");

	assert!(
		!Incremental::Probe(
			Root,

			&Pass_Identity,

			Incremental::Stage_Validate,

			"Stage_Tamper",
		)
		.Is_Hit()
	);

	let Report_Identity = Identity(
		&Incremental::Namespace_For_Stage(Incremental::Stage_Validate),

		Incremental::Stage_Validate,

		"Report_Stage_Tamper",

		"gen-report-stage",
	);

	let mut Report =
		::ValidateModel::Report::Report::New("Report_Stage_Tamper");

	Report.Pass("check", "ok");

	assert!(Incremental::Record_Report(
		Root,

		&Report_Identity,

		Incremental::Stage_Validate,

		"Report_Stage_Tamper",

		&Report,
	));

	assert!(
		Incremental::Probe_Report(
			Root,

			&Report_Identity,

			Incremental::Stage_Validate,

			"Report_Stage_Tamper",
		)
		.Is_Hit()
	);

	Tamper_Stage("maintain-validate", "Report_Stage_Tamper", "Maintain.Other");

	assert!(
		!Incremental::Probe_Report(
			Root,

			&Report_Identity,

			Incremental::Stage_Validate,

			"Report_Stage_Tamper",
		)
		.Is_Hit()
	);

	let Overrides = bbtree::unsync::BBTreeMap::new();

	let Scenario_Text = "Schema = \"land.scenario-runner.scenario/1\"\nID = \"repo-scenario-stage\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n";

	Scratch::Write::Fn(
		Root,

		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoStage.toml",

		Scenario_Text,
	);

	let Path = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoStage.toml",
	);

	let Path_Str = Path.to_str().expect("scenario path");

	let Run = ::Scenario::Runner::Run(Root, Path_Str, false, &Overrides)
		.expect("scenario run");

	assert_eq!(Run.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Definition =
		::Scenario::Schema::Parse(Scenario_Text).expect("scenario definition");

	let Before = ::Scenario::Cache::Run_Outcome_With(
		Root,

		&Definition,

		false,

		&Overrides,

		false,

		|| Err(String::from("must not run before tamper")),
	);

	assert!(Before.Result.is_ok());

	assert!(matches!(Before.Cache, Hosted::Stage::Cache_Status::Hit));

	Tamper_Stage(
		"maintain-test",

		"scenario:repo-scenario-stage",

		"Maintain.Other",
	);

	let Tampered = ::Scenario::Cache::Run_Outcome_With(
		Root,

		&Definition,

		false,

		&Overrides,

		false,

		|| Err(String::from("must run after tampered stage")),
	);

	assert!(Tampered.Result.is_err());

	assert!(matches!(Tampered.Cache, Hosted::Stage::Cache_Status::Miss));
}

#[test]
fn Generic_Report_Rows_Heal_Missing_HashCorrupt_And_Leased_Objects() {

	let _Serial = Serial::Fn();

	let Temp = Temp("generic-report-heal");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Report_Identity = |Name: &str| {
		Identity(
			"maintain-validate",

			Incremental::Stage_Validate,

			Name,

			"gen-report",
		)
	};

	let Report_Marker = |Identity: &Hosted::Stage::Cache::Identity,

	                     Name: &str,

	                     Digest: &str| {
		let Outputs = vec![Hosted::Stage::Cache::Output {
			At: Incremental::Report_At(Incremental::Stage_Validate, Name),

			Digest: Digest.to_string(),
		}];

		Hosted::Stage::Cache::Marker::New(
			Incremental::Stage_Validate,

			Identity,

			&Hosted::Stage::Cache::Digest_Outputs(&Outputs),

			Outputs,
		)
	};

	let Add_Report = |Name: &str, Bytes: &[u8], Store: bool| {
		let Identity = Report_Identity(Name);

		let Digest = Hosted::Digest::Bytes::Fn(Bytes);

		if Store {
			assert!(Hosted::Stage::Cache::Store_Object(
				&Manager, &Digest, Bytes
			));
		}

		let Marker = Report_Marker(&Identity, Name, &Digest);

		assert!(Hosted::Stage::Cache::Record(
			&Manager, Root, &Identity, &Marker
		));

		(Identity, Digest)
	};

	let (_Valid_Identity, _Valid_Digest) =
		Add_Report("Report_Valid", b"valid generic report bytes", true);

	let (_Hash_Identity, Hash_Digest) =
		Add_Report("Report_HashCorrupt", b"original report bytes", true);

	let Hash_Path = Hosted::Stage::Cache::Object_Path(&Manager, &Hash_Digest)
		.expect("hash corrupt report object path");

	std::fs::write(&Hash_Path, b"tampered report bytes")
		.expect("tamper report object");

	let _ = Add_Report("Report_Missing", b"missing report bytes", false);

	let (_Leased_Identity, Leased_Digest) =
		Add_Report("Report_Leased", b"leased report bytes", true);

	let Leased_Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-validate"
				&& Entry.Name == "Report_Leased"
		})
		.expect("leased report entry");

	let Leased_Key = Leased_Entry.Key().expect("leased report key");

	let Lease = Manager.Lease(&Leased_Key).expect("leased report lease");

	let Before_Outcomes = Incremental::Outcomes(Root);

	assert!(
		Before_Outcomes
			.iter()
			.any(|Each| Each.Name == "Report_Valid" && Each.Passed)
	);

	assert!(
		Before_Outcomes
			.iter()
			.any(|Each| Each.Name == "Report_Leased" && Each.Passed)
	);

	assert!(
		Before_Outcomes
			.iter()
			.any(|Each| Each.Name == "Report_HashCorrupt" && !Each.Passed)
	);

	assert!(
		Before_Outcomes
			.iter()
			.any(|Each| Each.Name == "Report_Missing" && !Each.Passed)
	);

	let Keep = vec![
		String::from("Report_Valid"),

		String::from("Report_HashCorrupt"),

		String::from("Report_Missing"),
	];

	let Report =
		Incremental::Prune(Root, Incremental::Stage_Validate, Some(&Keep), 64);

	assert_eq!(Report.Scanned, 4);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Corrupt, 2);

	assert_eq!(Report.Failed, 1);

	let Namespace_Row = Report
		.Namespaces
		.iter()
		.find(|Each| Each.Namespace == "maintain-validate")
		.expect("namespace row");

	assert_eq!(Namespace_Row.Scanned, 4);

	assert_eq!(Namespace_Row.Kept, 1);

	assert_eq!(Namespace_Row.Pruned, 1);

	assert_eq!(Namespace_Row.Corrupt, 2);

	assert_eq!(Namespace_Row.Failed, 1);

	assert!(Report.To_JSON()["namespaces"].as_array().is_some_and(|Rows| {
		Rows.iter().any(|Row| {
			Row["namespace"] == "maintain-validate" && Row["failed"] == 1
		})
	}));

	assert_eq!(
		Names(Root, "maintain-validate"),

		vec![String::from("Report_Leased"), String::from("Report_Valid")]
	);

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Leased_Digest).is_some()
	);

	let Outcomes = Incremental::Outcomes(Root);

	assert!(
		Outcomes.iter().any(|Each| Each.Name == "Report_Valid" && Each.Passed)
	);

	assert!(
		Outcomes.iter().any(|Each| Each.Name == "Report_Leased" && Each.Passed)
	);

	assert!(!Outcomes.iter().any(|Each| Each.Name == "Report_HashCorrupt"));

	assert!(!Outcomes.iter().any(|Each| Each.Name == "Report_Missing"));

	drop(Lease);

	let Retry =
		Incremental::Prune(Root, Incremental::Stage_Validate, Some(&Keep), 64);

	assert_eq!(Retry.Scanned, 2);

	assert_eq!(Retry.Kept, 1);

	assert_eq!(Retry.Pruned, 1);

	assert_eq!(Retry.Corrupt, 0);

	assert_eq!(Retry.Failed, 0);

	assert_eq!(
		Names(Root, "maintain-validate"),

		vec![String::from("Report_Valid")]
	);

	assert_eq!(
		Incremental::Invalidate(
			Root,

			Incremental::Stage_Validate,

			"Report_Valid"
		),

		1
	);

	assert!(Names(Root, "maintain-validate").is_empty());

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "Report_Valid")
	);
}

#[test]
fn Malformed_Scenario_Slot_And_Leased_Corrupt_Row_Are_Healed_With_Failed_Accounting()

 {

	let _Serial = Serial::Fn();

	let Temp = Temp("malformed-scenario-leased-corrupt");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Identity = Incremental::Identity_From_Digests(
		"maintain-test",

		"Maintain.Test",

		"scenario:tampered",

		"input-tampered",

		"owner-tampered",

		"gen-tampered",

		"config-tampered",
	)
	.expect("tampered scenario identity");

	let Outputs = vec![
		Incremental::Pass_Output("Maintain.Test", "scenario:tampered"),

		Hosted::Stage::Cache::Output {
			At: String::from("derivation:WrongScenarioReport#Output"),

			Digest: Hosted::Digest::Bytes::Fn(b"wrong scenario report"),
		},
	];

	let Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Test",

		&Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Outputs),

		Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	assert_eq!(
		Incremental::Invalidate(Root, "Maintain.Test", "scenario:tampered"),

		1
	);

	assert!(
		!Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:tampered")
	);

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,

			"Maintain.Test",

			"scenario:tampered",

			"different-generator",
		),

		1
	);

	assert!(
		!Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:tampered")
	);

	assert!(Hosted::Stage::Cache::Record(&Manager, Root, &Identity, &Marker));

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "scenario:tampered")
	);

	let Tampered_Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:tampered"
		})
		.expect("tampered scenario entry");

	let Tampered_Key = Tampered_Entry.Key().expect("tampered scenario key");

	let Tampered_Lease =
		Manager.Lease(&Tampered_Key).expect("tampered scenario lease");

	let Tampered_Keep = vec![String::from("scenario:tampered")];

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let Leased_Malformed =
		Incremental::Prune(Root, "Maintain.Test", Some(&Tampered_Keep), 64);

	assert_eq!(Leased_Malformed.Scanned, 1);

	assert_eq!(Leased_Malformed.Corrupt, 1);

	assert_eq!(Leased_Malformed.Pruned, 0);

	assert_eq!(Leased_Malformed.Failed, 1);

	assert!(Leased_Malformed.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Corrupt == 1
			&& Each.Failed == 1
	}));

	assert!(
		Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:tampered")
	);

	drop(Tampered_Lease);

	let Healed_Malformed =
		Incremental::Prune(Root, "Maintain.Test", Some(&Tampered_Keep), 64);

	assert_eq!(Healed_Malformed.Scanned, 1);

	assert_eq!(Healed_Malformed.Corrupt, 1);

	assert_eq!(Healed_Malformed.Pruned, 0);

	assert_eq!(Healed_Malformed.Failed, 0);

	assert!(
		!Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "scenario:tampered")
	);

	assert!(
		Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-validate",

		"Corrupt_Leased",

		"producer-corrupt",

		"source-corrupt",
	)
	.expect("corrupt leased key");

	assert!(
		Manager
			.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	let Lease = Manager.Lease(&Corrupt_Key).expect("corrupt lease");

	Incremental::Reset_Prune_State();

	let Leased =
		Incremental::Prune(Root, Incremental::Stage_Validate, None, 64);

	assert_eq!(Leased.Scanned, 1);

	assert_eq!(Leased.Corrupt, 1);

	assert_eq!(Leased.Failed, 1);

	assert!(Leased.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-validate"
			&& Each.Corrupt == 1
			&& Each.Failed == 1
	}));

	assert!(
		Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Corrupt_Leased")
	);

	drop(Lease);

	let Retry = Incremental::Prune(Root, Incremental::Stage_Validate, None, 64);

	assert_eq!(Retry.Scanned, 1);

	assert_eq!(Retry.Corrupt, 1);

	assert_eq!(Retry.Failed, 0);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Corrupt_Leased")
	);
}

#[test]
fn Scenario_Two_Output_Rows_Respect_Explicit_Keep_And_Per_Namespace_Cap() {

	let _Serial = Serial::Fn();

	let Temp = Temp("scenario-keep-cap");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Overrides = bbtree::unsync::BBTreeMap::new();

	let Scenario = |ID: &str| {
		format!(
			"Schema = \"land.scenario-runner.scenario/1\"\nID = \"{ID}\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = {{ actual = '{{\"value\":1}}', assertions = '[{{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}}]' }}\n"
		)
	};

	Scratch::Write::Fn(
		Root,

		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoA.toml",

		&Scenario("repo-scenario-a"),
	);

	Scratch::Write::Fn(
		Root,

		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoB.toml",

		&Scenario("repo-scenario-b"),
	);

	let RepoA = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoA.toml",
	);

	let RepoB = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoB.toml",
	);

	let Run = |Path: &std::path::Path| {
		let Result = ::Scenario::Runner::Run(
			Root,

			Path.to_str().expect("scenario path"),

			false,

			&Overrides,
		)
		.expect("scenario run");

		assert_eq!(Result.Report.Verdict, ::Scenario::Report::Verdict::Pass);
	};

	Run(&RepoA);

	std::thread::sleep(Duration::from_millis(3));

	Run(&RepoB);

	let Keep = vec![String::from("scenario:repo-scenario-b")];

	let Report = Incremental::Prune(Root, "Maintain.Test", Some(&Keep), 64);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Corrupt, 0);

	assert_eq!(Report.Failed, 0);

	assert_eq!(
		Names(Root, "maintain-test"),

		vec![String::from("scenario:repo-scenario-b")]
	);

	let Outcomes = Incremental::Outcomes(Root);

	assert!(
		!Outcomes.iter().any(|Each| Each.Name == "scenario:repo-scenario-a")
	);

	assert!(Outcomes.iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && Each.Passed
	}));

	let _ = Incremental::Invalidate_Stage(Root, "Maintain.Test");

	Run(&RepoA);

	std::thread::sleep(Duration::from_millis(3));

	Run(&RepoB);

	let Capped = LibraryMaintain::Test::Cache::Prune_Maintenance(Root, 1);

	assert_eq!(Capped.Scanned, 2);

	assert_eq!(Capped.Kept, 1);

	assert_eq!(Capped.Pruned, 1);

	assert_eq!(Capped.Corrupt, 0);

	assert_eq!(Capped.Failed, 0);

	assert!(Capped.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Kept == 1 && Each.Pruned == 1
	}));

	assert_eq!(
		Names(Root, "maintain-test"),

		vec![String::from("scenario:repo-scenario-b")]
	);

	let Capped_Outcomes = Incremental::Outcomes(Root);

	assert!(
		!Capped_Outcomes
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-a")
	);

	assert!(Capped_Outcomes.iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && Each.Passed
	}));
}

#[test]
fn Prune_Per_Namespace_Failed_Accounting_Sums_Across_Namespaces() {

	let _Serial = Serial::Fn();

	let Temp = Temp("multi-namespace-failed");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	assert!(Pass(
		Root,

		Incremental::Stage_Validate,

		"Leased_Validate",

		"gen-v1"
	));

	assert!(Pass(
		Root,

		Incremental::Stage_Validate,

		"Removable_Validate",

		"gen-v2"
	));

	assert!(Pass(Root, "Maintain.Test", "Leased_Test", "gen-t1"));

	assert!(Pass(Root, "Maintain.Test", "Removable_Test", "gen-t2"));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Leased_Validate = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-validate"
				&& Entry.Name == "Leased_Validate"
		})
		.expect("leased validate entry");

	let Leased_Validate_Key =
		Leased_Validate.Key().expect("leased validate key");

	let Leased_Test = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test" && Entry.Name == "Leased_Test"
		})
		.expect("leased test entry");

	let Leased_Test_Key = Leased_Test.Key().expect("leased test key");

	let Validate_Lease =
		Manager.Lease(&Leased_Validate_Key).expect("validate lease");

	let Test_Lease = Manager.Lease(&Leased_Test_Key).expect("test lease");

	let Keep = vec![String::from("Keep_Only")];

	let Report = Incremental::Prune(Root, "", Some(&Keep), 64);

	assert_eq!(Report.Scanned, 4);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Pruned, 4);

	assert_eq!(Report.Corrupt, 0);

	assert_eq!(Report.Failed, 2);

	assert_eq!(
		Report.Failed,

		Report.Namespaces.iter().map(|Each| Each.Failed).sum::<u64>()
	);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-validate"
			&& Each.Scanned == 2
			&& Each.Pruned == 2
			&& Each.Failed == 1
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Scanned == 2
			&& Each.Pruned == 2
			&& Each.Failed == 1
	}));

	assert!(
		Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Leased_Validate")
	);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Removable_Validate")
	);

	assert!(
		Names(Root, "maintain-test").iter().any(|Each| Each == "Leased_Test")
	);

	assert!(
		!Names(Root, "maintain-test")
			.iter()
			.any(|Each| Each == "Removable_Test")
	);

	drop(Validate_Lease);

	drop(Test_Lease);

	let Retry = Incremental::Prune(Root, "", Some(&Keep), 64);

	assert_eq!(Retry.Scanned, 2);

	assert_eq!(Retry.Pruned, 2);

	assert_eq!(Retry.Failed, 0);

	assert!(Names(Root, "maintain-validate").is_empty());

	assert!(Names(Root, "maintain-test").is_empty());
}

#[test]
fn Invalid_Identity_Verification_Marker_Is_Corrupt_And_Evicted() {

	let _Serial = Serial::Fn();

	let Temp = Temp("invalid-identity-marker");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Bad_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-validate",

		"Invalid_Identity",

		"gen-invalid",
	);

	let Outputs =
		vec![Incremental::Pass_Output("Maintain.Validate", "Invalid_Identity")];

	let Bad_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Validate",

		&Bad_Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Outputs),

		Outputs,
	);

	let Bad_Key = Hosted::Cache::Key::Key::Of(
		"maintain-validate",

		"Invalid_Identity",

		"producer-invalid",

		"source-invalid",
	)
	.expect("invalid identity key");

	assert!(Manager.Write(&Bad_Key, &Bad_Marker).is_ok());

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "Invalid_Identity")
	);

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,

			Incremental::Stage_Validate,

			"Invalid_Identity",

			"gen-invalid",
		),

		1
	);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Invalid_Identity")
	);

	assert!(Manager.Write(&Bad_Key, &Bad_Marker).is_ok());

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "Invalid_Identity")
	);

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let Report =
		Incremental::Prune(Root, Incremental::Stage_Validate, None, 64);

	assert_eq!(Report.Scanned, 1);

	assert_eq!(Report.Corrupt, 1);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 0);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Invalid_Identity")
	);

	assert!(
		Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);
}

#[test]
fn Invalid_Identity_Report_And_Scenario_Markers_Are_Corrupt_While_Gate_Section_Stays()

 {

	let _Serial = Serial::Fn();

	let Temp = Temp("invalid-identity-report-scenario");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	// A generic report row with an incomplete identity (empty configuration)
	// and a stored hash-valid report object is never listed by Outcomes and is
	// healed by prune.
	let Bad_Report_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-validate",

		"Invalid_Report",

		"gen-report",
	)
	.With_Input("input");

	let Report_Bytes = b"invalid identity report bytes";

	let Report_Digest = Hosted::Digest::Bytes::Fn(Report_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,

		&Report_Digest,

		Report_Bytes,
	));

	let Report_Outputs = vec![Hosted::Stage::Cache::Output {
		At: Incremental::Report_At("Maintain.Validate", "Invalid_Report"),

		Digest: Report_Digest,
	}];

	let Report_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Validate",

		&Bad_Report_Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Report_Outputs),

		Report_Outputs,
	);

	let Report_Key = Hosted::Cache::Key::Key::Of(
		"maintain-validate",

		"Invalid_Report",

		"producer-invalid",

		"source-invalid",
	)
	.expect("invalid report key");

	assert!(Manager.Write(&Report_Key, &Report_Marker).is_ok());

	// A real scenario two-output marker overwritten with an incomplete identity
	// (empty input digest) but a valid passing ScenarioReport payload object.
	let Overrides = bbtree::unsync::BBTreeMap::new();

	Scratch::Write::Fn(
		Root,

		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoB.toml",

		"Schema = \"land.scenario-runner.scenario/1\"\nID = \"repo-scenario-b\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n",
	);

	let RepoB = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoB.toml",
	);

	let Run_Result = ::Scenario::Runner::Run(
		Root,

		RepoB.to_str().expect("scenario path"),

		false,

		&Overrides,
	)
	.expect("scenario run");

	assert_eq!(Run_Result.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Real_Entry = Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == "maintain-test"
				&& Entry.Name == "scenario:repo-scenario-b"
		})
		.expect("real scenario entry");

	let Real_Marker = serde_json::from_value::<Hosted::Stage::Cache::Marker>(
		Real_Entry.Payload,
	)
	.expect("real scenario marker");

	let Scenario_Digest = Real_Marker.Outputs[1].Digest.clone();

	let Bad_Scenario_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-test",

		"scenario:repo-scenario-b",

		"gen-scenario",
	)
	.With_Configuration("config");

	let Scenario_Outputs = vec![
		Incremental::Pass_Output("Maintain.Test", "scenario:repo-scenario-b"),

		Hosted::Stage::Cache::Output {
			At: ::Scenario::Cache::Report_At("scenario:repo-scenario-b"),

			Digest: Scenario_Digest,
		},
	];

	let Bad_Scenario_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Test",

		&Bad_Scenario_Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Scenario_Outputs),

		Scenario_Outputs,
	);

	let Scenario_Key = Hosted::Cache::Key::Key::Of(
		"maintain-test",

		"scenario:repo-scenario-b",

		"producer-invalid",

		"source-invalid",
	)
	.expect("invalid scenario key");

	assert!(Manager.Write(&Scenario_Key, &Bad_Scenario_Marker).is_ok());

	// A valid gate outcome section marker is not a verification row and must
	// survive the identity-validity check.
	let Section_Identity =
		Identity("maintain-gate", "Maintain.Gate", "gate", "gen-gate-section");

	let Section_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("gate:Catalogue#Outcome"),

		Digest: Hosted::Digest::Bytes::Fn(b"gate-section"),
	}];

	let Section_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Gate",

		&Section_Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Section_Outputs),

		Section_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,

		Root,

		&Section_Identity,

		&Section_Marker,
	));

	assert!(Incremental::Outcomes(Root).is_empty());

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	let Report = Incremental::Prune(Root, "", None, 64);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Corrupt, 2);

	assert_eq!(Report.Pruned, 0);

	assert_eq!(Report.Kept, 0);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-validate"
			&& Each.Scanned == 1
			&& Each.Corrupt == 1
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Scanned == 1
			&& Each.Corrupt == 1
	}));

	assert!(
		!Report
			.Namespaces
			.iter()
			.any(|Each| { Each.Namespace == "maintain-gate" })
	);

	assert!(Names(Root, "maintain-validate").is_empty());

	assert!(Names(Root, "maintain-test").is_empty());

	assert!(Has_Gate_Section(Root));

	assert!(
		Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);
}

#[test]
fn Invalidate_Generator_Heals_Corrupt_And_Foreign_Slot_Entries_And_Keeps_Gate_Section()

 {

	let _Serial = Serial::Fn();

	let Temp = Temp("invalidate-generator-corrupt");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-validate",

		"Corrupt_Generator",

		"producer-corrupt",

		"source-corrupt",
	)
	.expect("corrupt generator key");

	assert!(
		Manager
			.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,

			Incremental::Stage_Validate,

			"Corrupt_Generator",

			"gen-current",
		),

		1
	);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Corrupt_Generator")
	);

	let Foreign_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-validate",

		"Foreign_Generator",

		"gen-foreign",
	)
	.With_Input("input-foreign")
	.With_Configuration("config-foreign");

	let Foreign_Outputs = vec![Incremental::Pass_Output(
		"Maintain.Validate",

		"Foreign_Generator",
	)];

	let Foreign_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Validate",

		&Foreign_Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Foreign_Outputs),

		Foreign_Outputs,
	);

	let mut Foreign_Value =
		serde_json::to_value(&Foreign_Marker).expect("foreign marker value");

	Foreign_Value["Schema"] = serde_json::json!("land.foreign-schema/1");

	let Foreign_Key = Hosted::Cache::Key::Key::Of(
		"maintain-validate",

		"Foreign_Generator",

		"producer-foreign",

		"source-foreign",
	)
	.expect("foreign generator key");

	assert!(Manager.Write(&Foreign_Key, &Foreign_Value).is_ok());

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,

			Incremental::Stage_Validate,

			"Foreign_Generator",

			"gen-current",
		),

		1
	);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Foreign_Generator")
	);

	let Section_Identity =
		Identity("maintain-gate", "Maintain.Gate", "gate", "gen-gate-section");

	let Section_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("gate:Catalogue#Outcome"),

		Digest: Hosted::Digest::Bytes::Fn(b"gate-section"),
	}];

	let Section_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Gate",

		&Section_Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Section_Outputs),

		Section_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,

		Root,

		&Section_Identity,

		&Section_Marker,
	));

	assert_eq!(
		Incremental::Invalidate_Generator(
			Root,

			Incremental::Stage_Gate,

			"gate",

			"gen-other",
		),

		0
	);

	assert!(Has_Gate_Section(Root));
}

#[test]
fn Invalidate_Slot_Heals_Corrupt_And_Foreign_Schema_Entries_And_Keeps_Gate_Section()

 {

	let _Serial = Serial::Fn();

	let Temp = Temp("invalidate-slot-corrupt");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-validate",

		"Corrupt_Slot",

		"producer-corrupt",

		"source-corrupt",
	)
	.expect("corrupt slot key");

	assert!(
		Manager
			.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	assert_eq!(
		Incremental::Invalidate(
			Root,

			Incremental::Stage_Validate,

			"Corrupt_Slot"
		),

		1
	);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Corrupt_Slot")
	);

	let Foreign_Identity = Identity(
		"maintain-validate",

		Incremental::Stage_Validate,

		"Foreign_Slot",

		"gen-foreign",
	);

	let Foreign_Outputs = vec![Incremental::Pass_Output(
		Incremental::Stage_Validate,

		"Foreign_Slot",
	)];

	let Foreign_Marker = Hosted::Stage::Cache::Marker::New(
		Incremental::Stage_Validate,

		&Foreign_Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Foreign_Outputs),

		Foreign_Outputs,
	);

	let mut Foreign_Value = serde_json::to_value(&Foreign_Marker)
		.expect("foreign slot marker value");

	Foreign_Value["Schema"] = serde_json::json!("land.foreign-schema/1");

	let Foreign_Key = Hosted::Cache::Key::Key::Of(
		"maintain-validate",

		"Foreign_Slot",

		"producer-foreign",

		"source-foreign",
	)
	.expect("foreign slot key");

	assert!(Manager.Write(&Foreign_Key, &Foreign_Value).is_ok());

	assert_eq!(
		Incremental::Invalidate(
			Root,

			Incremental::Stage_Validate,

			"Foreign_Slot"
		),

		1
	);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Foreign_Slot")
	);

	let Section_Identity =
		Identity("maintain-gate", "Maintain.Gate", "gate", "gen-gate-section");

	let Section_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("gate:Catalogue#Outcome"),

		Digest: Hosted::Digest::Bytes::Fn(b"gate-section"),
	}];

	let Section_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Gate",

		&Section_Identity,

		&Hosted::Stage::Cache::Digest_Outputs(&Section_Outputs),

		Section_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,

		Root,

		&Section_Identity,

		&Section_Marker,
	));

	assert_eq!(
		Incremental::Invalidate(Root, Incremental::Stage_Gate, "gate"),

		0
	);

	assert!(Has_Gate_Section(Root));
}

#[test]
fn Prune_And_Invalidate_Are_NoOp_Under_Bypass_Scope_With_Pending_Preserved() {

	let _Serial = Serial::Fn();

	let Temp = Temp("bypass-maintenance");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	Hosted::Stage::Reset();

	assert!(Pass(Root, Incremental::Stage_Validate, "Bypass_Keep", "gen-1"));

	assert!(Pass(
		Root,

		Incremental::Stage_Validate,

		"Bypass_Invalidated",

		"gen-2"
	));

	assert!(Pass(Root, "Maintain.Test", "Bypass_Test", "gen-t"));

	let Seeded =
		Incremental::Prune(Root, Incremental::Stage_Validate, None, 64);

	assert_eq!(Incremental::Last_Prune().expect("seeded prune"), Seeded);

	assert_eq!(
		Incremental::Invalidate(
			Root,

			Incremental::Stage_Validate,

			"Bypass_Invalidated"
		),

		1
	);

	assert_eq!(Incremental::Last_Invalidated(), 1);

	assert!(Incremental::Last_Prune().is_some());

	Hosted::Stage::Reset();

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		assert!(Incremental::Bypass_Active());

		assert_eq!(
			Incremental::Prune(Root, Incremental::Stage_Validate, None, 64),

			Incremental::Prune_Report::default()
		);

		assert!(Incremental::Last_Prune().is_none());

		assert_eq!(Incremental::Last_Invalidated(), 1);

		assert_eq!(
			Incremental::Invalidate(
				Root,

				Incremental::Stage_Validate,

				"Bypass_Keep"
			),

			0
		);

		assert_eq!(
			Incremental::Invalidate_Generator(
				Root,

				Incremental::Stage_Validate,

				"Bypass_Keep",

				"different-generator",
			),

			0
		);

		assert_eq!(
			Incremental::Invalidate_Stage(Root, Incremental::Stage_Validate),

			0
		);

		assert_eq!(
			Incremental::Invalidate_Cross_Owner(
				Root,

				&[String::from(
					"Element/Maintain/Configuration/Source/Registry.rs"
				)],
			),

			0
		);

		assert_eq!(Incremental::Last_Invalidated(), 1);

		assert!(Incremental::Last_Prune().is_none());

		assert!(
			Names(Root, "maintain-validate")
				.iter()
				.any(|Each| Each == "Bypass_Keep")
		);

		assert!(
			Names(Root, "maintain-test")
				.iter()
				.any(|Each| Each == "Bypass_Test")
		);

		assert!(
			!Hosted::Stage::Read()
				.iter()
				.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
		);
	}

	assert!(!Incremental::Bypass_Active());

	let After = Incremental::Prune(Root, "", None, 64);

	assert_eq!(After.Invalidated, 1);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(Incremental::Last_Prune().expect("after bypass prune"), After);

	assert!(
		Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Bypass_Keep")
	);

	assert!(
		Names(Root, "maintain-test").iter().any(|Each| Each == "Bypass_Test")
	);

	assert!(
		Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);
}

#[test]
fn Bypass_Scope_Inherit_Carries_Bypass_Into_Pool_Workers() {

	let _Serial = Serial::Fn();

	let Outer = Incremental::Bypass_Active();

	assert!(!Outer);

	let Normal = ::Runtime::Pool::Ordered::Fn::Fn(&[1usize, 2], |_| {
		let _Guard = Incremental::Bypass_Scope::Inherit(Outer);

		Incremental::Bypass_Active()
	})
	.expect("normal ordered pool");

	assert_eq!(Normal, vec![false, false]);

	let _Outer = Incremental::Bypass_Scope::Enter();

	let Outer = Incremental::Bypass_Active();

	assert!(Outer);

	let Workers = ::Runtime::Pool::Ordered::Fn::Fn(&[1usize, 2, 3], |_| {
		let _Guard = Incremental::Bypass_Scope::Inherit(Outer);

		Incremental::Bypass_Active()
	})
	.expect("bypass ordered pool");

	assert_eq!(Workers, vec![true, true, true]);
}

#[test]
fn Bypass_Scope_Inherit_Disables_Probe_And_Record_On_Pool_Workers() {

	let _Serial = Serial::Fn();

	let Temp = Temp("bypass-inherit-pool-ledger");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Stage = Incremental::Stage_Validate;

	let Namespace = Incremental::Namespace_For_Stage(Stage);

	let Identity =
		Identity(&Namespace, Stage, "Pool_Bypass_Row", "gen-pool-bypass");

	assert!(Incremental::Record(Root, &Identity, Stage, "Pool_Bypass_Row",));

	let Outer = Incremental::Bypass_Active();

	assert!(!Outer);

	let Normal = ::Runtime::Pool::Ordered::Fn::Fn(&[0usize, 1], |Index| {
		let _Guard = Incremental::Bypass_Scope::Inherit(Outer);

		let Name = format!("Pool_Normal_Recorded_{Index}");

		(
			Incremental::Probe(Root, &Identity, Stage, "Pool_Bypass_Row")
				.Is_Hit(),

			Incremental::Record(Root, &Identity, Stage, &Name),
		)
	})
	.expect("normal bypass ledger pool");

	assert_eq!(Normal, vec![(true, true), (true, true)]);

	assert!(
		Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Pool_Normal_Recorded_0")
	);

	assert!(
		Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Pool_Normal_Recorded_1")
	);

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		let Outer = Incremental::Bypass_Active();

		assert!(Outer);

		let Workers = ::Runtime::Pool::Ordered::Fn::Fn(&[0usize, 1], |Index| {
			let _Guard = Incremental::Bypass_Scope::Inherit(Outer);

			let Name = format!("Pool_Bypass_Recorded_{Index}");

			(
				Incremental::Bypass_Active(),

				Incremental::Probe(Root, &Identity, Stage, "Pool_Bypass_Row")
					.Is_Hit(),

				Incremental::Record(Root, &Identity, Stage, &Name),
			)
		})
		.expect("bypass ledger pool");

		assert_eq!(Workers, vec![(true, false, false), (true, false, false)]);
	}

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Pool_Bypass_Recorded_0")
	);

	assert!(
		!Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Pool_Bypass_Recorded_1")
	);

	assert!(
		Names(Root, "maintain-validate")
			.iter()
			.any(|Each| Each == "Pool_Bypass_Row")
	);
}

use std::{
	path::Path,
	sync::atomic::{AtomicUsize, Ordering},
	time::Duration,
};

use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};
