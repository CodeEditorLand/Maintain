//! # Test::VerifyCacheGc::Report::Stage_Cache_Collect_With_Dead_And_Virtual_Report_Retention_Work: stage cache Collect_With_Dead evicts dead rows and Collect retains a referenced report object.

/// Stage cache Collect_With_Dead evicts dead rows and Collect retains a referenced report object.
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

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Identity::Fn as Identity;
use crate::Support::Names::Fn as Names;
use crate::Support::Pass::Fn as Pass;
use crate::Support::Temp::Fn as Temp;
