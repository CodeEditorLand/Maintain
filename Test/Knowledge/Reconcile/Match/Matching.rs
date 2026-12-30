//! # Test::Knowledge::Reconcile::Match::Matching: A matching pair reports no difference.

/// A matching pair reports no difference.
#[test]
fn Fn() {
	let Each = crate::Support::Root::Fn("matching");

	crate::Support::Plan::Fn(&Each, &["A"]);

	crate::Support::Receipt::Fn(&Each, &["A"]);

	let Report = Reconcile::Fn::Fn(&Each).expect("the pair reconciles");

	assert_eq!(Report.Operation, 1);

	assert_eq!(Report.Receipt, 1);

	assert!(Report.Missing.is_empty());

	assert!(Report.Stale.is_empty());

	TestSupport::Scratch::Clean::Fn(&Each);
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use ::Knowledge::{Database, Export, Reader, Record, Scope};
use LibraryMaintain::Knowledge::Reconcile;
use Tabular::Storage::Table;
