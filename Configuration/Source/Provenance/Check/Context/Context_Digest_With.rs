//! # Provenance::Check::Context::Context_Digest_With: semantic context digest over caller-supplied per-shard Merkle roots

/// `Context_Digest` over caller-supplied per-shard Merkle roots, so a caller
/// that already verified the shards does not read the store member tables a
/// second time.
pub fn Fn(
	Root: &Path,

	Ledger: &crate::Registry::Ledger::RegistryLedgerRow,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,

	Shard_Roots: &[(String, String)],
) -> String {
	let Session = ::Generator::Provenance::Digest::Session::Struct::New(Root, Snapshot);

	let mut Parts: Vec<String> = Vec::new();

	for Row in &Ledger.Generators {
		if Row.Status == "Retired" {
			continue;
		}

		Parts.push(
			[
				String::from("generator"),
				Row.ID.clone(),
				Row.Owner.clone(),
				Row.Producer.clone(),
				Row.Version.clone(),
				Row.Schema.clone(),
				Row.Certificate.clone(),
				Row.Regen.clone(),
				Row.Policy.clone(),
				Row.CertificatePolicy.clone(),
				Row.Gate.clone(),
				Row.Source.clone(),
				String::from(Source_Exists::Fn(Root, &Row.Source)),
				Row.Model.clone(),
				Row.Renderer.clone(),
				Row.Effect.clone(),
				Row.Inputs.join("\u{1e}"),
				Row.Outputs.join("\u{1e}"),
				Certificate_Context::Fn(
					Root,
					&Session,
					&Row.Certificate,
					Shard_Roots,
				),
			]
			.join("\u{1f}"),
		);
	}

	for Row in &Ledger.Artifacts {
		Parts.push(
			[
				String::from("artifact"),
				Row.ID.clone(),
				Row.Domain.clone(),
				Row.Producer.clone(),
				Row.Version.clone(),
				Row.Schema.clone(),
				Row.Certificate.clone(),
				Row.Regen.clone(),
				Row.Policy.clone(),
				Row.CertificatePolicy.clone(),
				Row.Gate.clone(),
				Row.Source.clone(),
				String::from(Source_Exists::Fn(Root, &Row.Source)),
				Row.Inputs.join("\u{1e}"),
				Row.Outputs.join("\u{1e}"),
				Certificate_Context::Fn(
					Root,
					&Session,
					&Row.Certificate,
					Shard_Roots,
				),
			]
			.join("\u{1f}"),
		);
	}

	Parts.push(format!(
		"shards\u{1f}{}",
		Store::Shard::Merkle::Root_All_From_Roots(Shard_Roots)
	));

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

use std::path::Path;

use super::{Certificate_Context, Source_Exists};
