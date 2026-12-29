//! # Test::Knowledge::Reconcile::Support::WriteFailedReceipt: Write a receipt whose status is not a success status.

/// Write a receipt whose status is not a success status.
pub(crate) fn Fn(Root:&Path, Identity:&str) {
	let Value = Record::Receipt::Type {
		Artifact:"Target/Knowledge/Plan/IPCStat.ts".to_string(),

		Attempt:"attempt".to_string(),

		Bytes:0,

		Element:"Test".to_string(),

		Evidence:"Test".to_string(),

		Operation:Identity.to_string(),

		Projection:Projection(Root),

		Schema:Record::ReceiptSchema::Const.to_string(),

		Status:"Failed".to_string(),
	};

	Export::Fn::Fn(Root, &Value).expect("the receipt is written");
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;

use crate::Support::Projection::Fn as Projection;
