//! # Test::Knowledge::Reconcile::Refuse::BareNameReceiptIsLegacy: A v1 receipt names the family without a generation; it is reported.

/// A v1 receipt names the family without a generation; it is reported.
#[test]
fn Fn() {
	let Each = crate::Support::Root::Fn("legacy");

	let _ = std::fs::remove_dir_all(&Each);

	crate::Support::Plan::Fn(&Each, &["A"]);

	crate::Support::WriteLegacyReceipt::Fn(&Each, "A");

	let Report = Reconcile::Fn::Fn(&Each).expect("the pair reconciles");

	assert_eq!(
		(Report.Legacy.clone(), Report.Foreign.clone()),
		(vec!["A".to_string()], Vec::new())
	);

	assert_eq!(Report.Missing, vec!["A".to_string()]);

	let _ = std::fs::remove_dir_all(&Each);
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;
