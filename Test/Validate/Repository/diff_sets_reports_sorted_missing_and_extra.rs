//! # Test::Validate::Repository::diff_sets_reports_sorted_missing_and_extra: Diff sets reports sorted missing and extra.

/// Diff sets reports sorted missing and extra.
#[test]
fn diff_sets_reports_sorted_missing_and_extra() {

	let Expected =
		vec![String::from("b"), String::from("a"), String::from("c")];

	let Actual = vec![String::from("c"), String::from("d")];

	let Diff = Repository::Diff_Sets(&Expected, &Actual);

	assert_eq!(Diff.Missing, vec![String::from("a"), String::from("b")]);

	assert_eq!(Diff.Extra, vec![String::from("d")]);
}

use ::ValidateModel::Repository;
