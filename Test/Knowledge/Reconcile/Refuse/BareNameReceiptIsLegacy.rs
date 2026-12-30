//! # Test::Knowledge::Reconcile::Refuse::BareNameReceiptIsLegacy: A v1 receipt names the family without a generation; it is reported.

/// A v1 receipt names the family without a generation; it is reported.
#[test]
fn Fn() {
	let Each = crate::Support::Root::Fn("legacy");

	crate::Support::Plan::Fn(&Each, &["A"]);

	crate::Support::WriteLegacyReceipt::Fn(&Each, "A");

	let Report = Reconcile::Fn::Fn(&Each).expect("the pair reconciles");

	assert_eq!(
		(Report.Legacy.clone(), Report.Foreign.clone()),
		(vec!["A".to_string()], Vec::new())
	);

	assert_eq!(Report.Missing, vec!["A".to_string()]);

	TestSupport::Scratch::Clean::Fn(&Each);
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use ::Knowledge::{Database, Export, Reader, Record, Scope};
use LibraryMaintain::Knowledge::Reconcile;
use Tabular::Storage::Table;
