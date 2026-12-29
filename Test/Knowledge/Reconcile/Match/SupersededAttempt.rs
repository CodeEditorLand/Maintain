//! # Test::Knowledge::Reconcile::Match::SupersededAttempt: A failed attempt followed by a success is history, not a defect.

/// A failed attempt followed by a success is history, not a defect.
#[test]
fn Fn() {
	let Each = crate::Support::Root::Fn("superseded");

	let _ = std::fs::remove_dir_all(&Each);

	crate::Support::Plan::Fn(&Each, &["A"]);

	crate::Support::WriteFailedReceipt::Fn(&Each, "A");

	crate::Support::Receipt::Fn(&Each, &["A"]);

	let Report = Reconcile::Fn::Fn(&Each).expect("the pair reconciles");

	assert!(
		Report.Missing.is_empty(),
		"a successful attempt satisfies the operation"
	);

	assert!(
		Report.Failed.is_empty(),
		"the failure is superseded, not outstanding"
	);

	assert_eq!(
		Report.Superseded,
		vec!["A".to_string()],
		"the failed attempt is kept as history"
	);

	let _ = std::fs::remove_dir_all(&Each);
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;
