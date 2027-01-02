//! # Test::Validate::Repository::report_severities_summarise_and_strict_mode_only_affects_passing: Report severities summarise and strict mode only affects passing.

/// Report severities summarise and strict mode only affects passing.
#[test]
fn report_severities_summarise_and_strict_mode_only_affects_passing() {

	let mut Report = Report::Report::New("demo");

	Report.Pass("ok", "");

	Report.Warn("debt", "detail");

	Report.Error("bad", "");

	let Counts = Report.Counts();

	assert_eq!(Counts.Error, 1);

	assert_eq!(Counts.Pass, 1);

	assert_eq!(Counts.Warning, 1);

	assert_eq!(Counts.Info, 0);

	assert!(!Report.Ok(false));

	assert!(!Report.Ok(true));

	let mut Clean = Report::Report::New("clean");

	Clean.Pass("ok", "");

	Clean.Warn("debt", "");

	assert!(Clean.Ok(false));

	assert!(!Clean.Ok(true));
}

use ::ValidateModel::Report;
