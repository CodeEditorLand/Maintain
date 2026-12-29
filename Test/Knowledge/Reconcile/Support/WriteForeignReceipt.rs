//! # Test::Knowledge::Reconcile::Support::WriteForeignReceipt: Write a receipt that names a different projection.

/// Write a receipt that names a different projection.
pub(crate) fn Fn(Root:&Path, Identity:&str) {
	let Value = Record::Receipt::Type {
		Artifact:Artifact.to_string(),

		Attempt:WriteArtifact(Root),

		Bytes:Body.len() as u64,

		Element:"Test".to_string(),

		Evidence:"Test".to_string(),

		Operation:Identity.to_string(),

		Projection:"Other".to_string(),

		Schema:Record::ReceiptSchema::Const.to_string(),

		Status:"Generated".to_string(),
	};

	Export::Fn::Fn(Root, &Value).expect("the receipt is written");
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;

use crate::{
	Config::{Artifact::Const as Artifact, Body::Const as Body},
	Support::WriteArtifact::Fn as WriteArtifact,
};
