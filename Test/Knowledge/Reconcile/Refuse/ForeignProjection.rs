//! # Test::Knowledge::Reconcile::Refuse::ForeignProjection: A receipt from another projection never satisfies this Plan.

/// A receipt from another projection never satisfies this Plan.
#[test]
fn Fn() {
	let Each = crate::Support::Root::Fn("foreign");

	let _ = std::fs::remove_dir_all(&Each);

	crate::Support::Plan::Fn(&Each, &["A"]);

	crate::Support::WriteForeignReceipt::Fn(&Each, "A");

	let Report = Reconcile::Fn::Fn(&Each).expect("the pair reconciles");

	assert_eq!(Report.Foreign, vec!["A".to_string()]);

	assert_eq!(
		Report.Missing,
		vec!["A".to_string()],
		"a foreign receipt leaves the operation unsatisfied"
	);

	let _ = std::fs::remove_dir_all(&Each);
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;
