//! # Test::Knowledge::Reconcile::Projection::UnverifiedArtifact: A receipt whose artifact is absent is unverified, not accepted.

/// A receipt whose artifact is absent is unverified, not accepted.
#[test]
fn Fn() {
	let Each = crate::Support::Root::Fn("unverified");

	crate::Support::Plan::Fn(&Each, &["A"]);

	crate::Support::Receipt::Fn(&Each, &["A"]);

	std::fs::remove_file(Each.join(crate::Config::Artifact::Const))
		.expect("the artifact is removed");

	let Report = Reconcile::Fn::Fn(&Each).expect("the pair reconciles");

	assert_eq!(Report.Unverified, vec!["A".to_string()]);

	assert_eq!(Report.Missing, vec!["A".to_string()]);

	TestSupport::Scratch::Clean::Fn(&Each);
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use ::Knowledge::{Database, Export, Reader, Record, Scope};
use LibraryMaintain::Knowledge::Reconcile;
use Tabular::Storage::Table;
