//! # Test::Knowledge::Reconcile::Refuse::SameNameDifferentGenerationIsRefused: A receipt from one generation of `IPC` cannot satisfy the next.

/// A receipt from one generation of `IPC` cannot satisfy the next.
#[test]
fn Fn() {
	let Each = crate::Support::Root::Fn("generation");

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

	TestSupport::Scratch::Clean::Fn(&Each);
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use ::Knowledge::{Database, Export, Reader, Record, Scope};
use LibraryMaintain::Knowledge::Reconcile;
use Tabular::Storage::Table;
