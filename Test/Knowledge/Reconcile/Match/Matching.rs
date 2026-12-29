//! # Test::Knowledge::Reconcile::Match::Matching: A matching pair reports no difference.

/// A matching pair reports no difference.
#[test]
fn Fn() {
	let Each = crate::Support::Root::Fn("matching");

	let _ = std::fs::remove_dir_all(&Each);

	crate::Support::Plan::Fn(&Each, &["A"]);

	crate::Support::Receipt::Fn(&Each, &["A"]);

	let Report = Reconcile::Fn::Fn(&Each).expect("the pair reconciles");

	assert_eq!(Report.Operation, 1);

	assert_eq!(Report.Receipt, 1);

	assert!(Report.Missing.is_empty());

	assert!(Report.Stale.is_empty());

	let _ = std::fs::remove_dir_all(&Each);
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;
