//! # Test::Knowledge::Reconcile::Support::WriteLegacyReceipt: Write a v1 receipt: the family name without a generation.

use std::path::{Path, PathBuf};

use LibraryMaintain::{
	Identity::{Digest, Profile},
	Knowledge::{Database, Export, Reader, Reconcile, Record, Scope},
};
use Tabular::Table;

/// Write a v1 receipt: the family name without a generation.
pub(crate) fn Fn(Root:&Path, Identity:&str) {
	let Value = Record::Receipt::Type {
		Artifact:Artifact.to_string(),

		Attempt:WriteArtifact(Root),

		Bytes:Body.len() as u64,

		Element:"Test".to_string(),

		Evidence:"Test".to_string(),

		Operation:Identity.to_string(),

		Projection:"IPC".to_string(),

		Schema:Record::ReceiptSchema::Const.to_string(),

		Status:"Generated".to_string(),
	};

	Export::Fn::Fn(Root, &Value).expect("the receipt is written");
}
