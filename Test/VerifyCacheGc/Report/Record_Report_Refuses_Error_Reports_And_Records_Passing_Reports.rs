//! # Test::VerifyCacheGc::Report::Record_Report_Refuses_Error_Reports_And_Records_Passing_Reports: Record_Report refuses reports with Error rows and records passing reports.

/// Record_Report refuses reports with Error rows and records passing reports.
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

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Identity::Fn as Identity;
use crate::Support::Temp::Fn as Temp;
