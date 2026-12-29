//! # Test::Knowledge::Reconcile::Match::Disagreeing: A disagreeing pair reports both directions.

/// A disagreeing pair reports both directions.
#[test]
fn Fn() {
	let Each = crate::Support::Root::Fn("disagreeing");

	let _ = std::fs::remove_dir_all(&Each);

	crate::Support::Plan::Fn(&Each, &["A", "B"]);

	crate::Support::Receipt::Fn(&Each, &["C"]);

	let Report = Reconcile::Fn::Fn(&Each).expect("the pair reconciles");

	assert_eq!(Report.Missing, vec!["A".to_string(), "B".to_string()]);

	assert_eq!(Report.Stale, vec!["C".to_string()]);

	let _ = std::fs::remove_dir_all(&Each);
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;
