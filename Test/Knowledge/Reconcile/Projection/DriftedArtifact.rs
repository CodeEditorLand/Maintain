//! # Test::Knowledge::Reconcile::Projection::DriftedArtifact: A receipt whose artifact was rewritten no longer qualifies the operation.

/// A receipt whose artifact was rewritten no longer qualifies the operation.
#[test]
fn Fn() {
	let Each = crate::Support::Root::Fn("drifted");

	let _ = std::fs::remove_dir_all(&Each);

	crate::Support::Plan::Fn(&Each, &["A"]);

	crate::Support::Receipt::Fn(&Each, &["A"]);

	std::fs::write(
		Each.join(crate::Config::Artifact::Const),
		"rewritten by another run",
	)
	.expect("the artifact is rewritten");

	let Report = Reconcile::Fn::Fn(&Each).expect("the pair reconciles");

	assert_eq!(Report.Drifted, vec!["A".to_string()]);

	assert_eq!(
		Report.Missing,
		vec!["A".to_string()],
		"a drifted artifact leaves the operation unsatisfied"
	);

	let _ = std::fs::remove_dir_all(&Each);
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;
