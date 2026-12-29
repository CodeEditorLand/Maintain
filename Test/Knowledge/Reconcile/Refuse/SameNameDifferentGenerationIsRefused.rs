//! # Test::Knowledge::Reconcile::Refuse::SameNameDifferentGenerationIsRefused: A receipt from one generation of `IPC` cannot satisfy the next.

/// A receipt from one generation of `IPC` cannot satisfy the next.
#[test]
fn Fn() {
	let Each = crate::Support::Root::Fn("generation");

	let _ = std::fs::remove_dir_all(&Each);

	crate::Support::Plan::Fn(&Each, &["A"]);

	crate::Support::Receipt::Fn(&Each, &["A"]);

	assert!(
		Reconcile::Fn::Fn(&Each)
			.expect("the pair reconciles")
			.Missing
			.is_empty(),
		"the first generation is satisfied"
	);

	// The selection changes; the file keeps its name.
	crate::Support::Plan::Fn(&Each, &["B"]);

	let Second = Reconcile::Fn::Fn(&Each).expect("the pair reconciles");

	assert_eq!(
		Second.Foreign,
		vec!["A".to_string()],
		"the receipt names another generation"
	);

	assert!(
		Second.Missing.contains(&"B".to_string()),
		"the new generation has no receipt"
	);

	let _ = std::fs::remove_dir_all(&Each);
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;
