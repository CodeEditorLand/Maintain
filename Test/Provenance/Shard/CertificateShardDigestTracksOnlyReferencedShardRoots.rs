//! # Test::Provenance::Shard::CertificateShardDigestTracksOnlyReferencedShardRoots: certificate shard digests include only referenced shard roots so a change invalidates only certificates referencing it.

/// Certificate shard digests include only referenced shard roots so a change invalidates only certificates referencing it.
#[test]
fn CertificateShardDigestTracksOnlyReferencedShardRoots() {
	let Root = Scratch("certificate-shard");

	let Store_Path = Seed_Shard_Store(&Root);

	let Roots = Provenance::Shard::Roots(&Root).expect("shard roots");

	let Row = |Path: &str| {
		Hosted::Certificate::DigestRow {
			Path: Path.to_string(),

			Kind: String::from("Section"),

			SHA256: String::from("x"),

			Bytes: 1,

			Policy: String::from("CheckedIn"),
		}
	};

	let Contract = Shard_Certificate(
		vec![Row("Target/Knowledge.redb#Contract.Command")],
		Vec::new(),
	);

	let Upstream = Shard_Certificate(
		vec![Row("Target/Knowledge.redb#Upstream.Constant")],
		Vec::new(),
	);

	let Plain =
		Shard_Certificate(vec![Row("Element/Test/Input.txt")], Vec::new());

	let Contract_Digest =
		Provenance::Shard::Certificate_Shard_Digest(&Roots, &Contract);

	let Upstream_Digest =
		Provenance::Shard::Certificate_Shard_Digest(&Roots, &Upstream);

	assert!(!Contract_Digest.is_empty());

	assert_ne!(Contract_Digest, Upstream_Digest);

	assert!(
		Provenance::Shard::Certificate_Shard_Digest(&Roots, &Plain).is_empty()
	);

	assert_eq!(
		Provenance::Shard::Section_Shards(
			"Target/Knowledge.redb#Contract.Command"
		),
		vec!["Contract"]
	);

	assert_eq!(
		Provenance::Shard::Section_Shards(
			"Target/Knowledge.redb#DerivedDecisionPolicy"
		),
		vec!["Derived"]
	);

	assert!(
		Provenance::Shard::Section_Shards("Element/Test/Input.txt").is_empty()
	);

	// Changing the Contract shard changes only the digest of certificates that
	// reference that shard; a certificate on another shard keeps its digest.
	Store::Contract::Command::Write(
		&Store_Path,
		&[Command_Row("test.command", 1), Command_Row("test.command.two", 2)],
	)
	.expect("mutate contract shard");

	let Changed_Roots =
		Provenance::Shard::Roots(&Root).expect("changed shard roots");

	assert_ne!(
		Provenance::Shard::Certificate_Shard_Digest(&Changed_Roots, &Contract),
		Contract_Digest
	);

	assert_eq!(
		Provenance::Shard::Certificate_Shard_Digest(&Changed_Roots, &Upstream),
		Upstream_Digest
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryMaintain::Provenance;

use crate::Support::Ledger::Scratch::Fn as Scratch;
use crate::Support::Shard::Command_Row::Fn as Command_Row;
use crate::Support::Shard::Seed_Shard_Store::Fn as Seed_Shard_Store;
use crate::Support::Shard::Shard_Certificate::Fn as Shard_Certificate;
