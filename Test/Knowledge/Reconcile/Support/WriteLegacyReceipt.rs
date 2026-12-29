//! # Test::Knowledge::Reconcile::Support::WriteLegacyReceipt: Write a v1 receipt: the family name without a generation.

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

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;

use crate::{
	Config::{Artifact::Const as Artifact, Body::Const as Body},
	Support::WriteArtifact::Fn as WriteArtifact,
};
