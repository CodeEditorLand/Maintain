//! # Test::Knowledge::Reconcile::Projection::UnverifiedArtifact: A receipt whose artifact is absent is unverified, not accepted.

/// A receipt whose artifact is absent is unverified, not accepted.
#[test]
fn Fn() {
	let Each = crate::Support::Root::Fn("unverified");

	let _ = std::fs::remove_dir_all(&Each);

	crate::Support::Plan::Fn(&Each, &["A"]);

	crate::Support::Receipt::Fn(&Each, &["A"]);

	std::fs::remove_file(Each.join(crate::Config::Artifact::Const))
		.expect("the artifact is removed");

	let Report = Reconcile::Fn::Fn(&Each).expect("the pair reconciles");

	assert_eq!(Report.Unverified, vec!["A".to_string()]);

	assert_eq!(Report.Missing, vec!["A".to_string()]);

	let _ = std::fs::remove_dir_all(&Each);
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;
