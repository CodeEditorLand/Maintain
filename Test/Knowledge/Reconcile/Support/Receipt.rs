//! # Test::Knowledge::Reconcile::Support::Receipt: Write an Export holding receipts for these operation identities.

use std::path::{Path, PathBuf};

use LibraryMaintain::{
	Identity::{Digest, Profile},
	Knowledge::{Database, Export, Reader, Reconcile, Record, Scope},
};
use Tabular::Table;

/// Write an Export holding receipts for these operation identities.
pub(crate) fn Fn(Root:&Path, Identities:&[&str]) {
	let Attempt = crate::Support::WriteArtifact::Fn(Root);

	for Each in Identities {
		let Value = Record::Receipt::Type {
			Artifact:Artifact.to_string(),

			Attempt:Attempt.clone(),

			Bytes:Body.len() as u64,

			Element:"Test".to_string(),

			Evidence:"Test".to_string(),

			Operation:Each.to_string(),

			Projection:Projection(Root),

			Schema:Record::ReceiptSchema::Const.to_string(),

			Status:"Generated".to_string(),
		};

		Export::Fn::Fn(Root, &Value).expect("the receipt is written");
	}
}
