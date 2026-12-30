//! # Test::Knowledge::Reconcile::Match::FailedReceipt: A receipt that reports failure does not satisfy its operation.

/// A receipt that reports failure does not satisfy its operation.
#[test]
fn Fn() {
	let Each = crate::Support::Root::Fn("failed");

	crate::Support::Plan::Fn(&Each, &["A"]);

	crate::Support::WriteFailedReceipt::Fn(&Each, "A");

	let Report = Reconcile::Fn::Fn(&Each).expect("the pair reconciles");

	assert_eq!(
		Report.Missing,
		vec!["A".to_string()],
		"a failed receipt leaves the operation unsatisfied"
	);

	assert_eq!(Report.Failed, vec!["A".to_string()]);

	assert!(Report.Stale.is_empty());

	assert!(Report.Superseded.is_empty());

	TestSupport::Scratch::Clean::Fn(&Each);
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use ::Knowledge::{Database, Export, Reader, Record, Scope};
use LibraryMaintain::Knowledge::Reconcile;
use Tabular::Storage::Table;
