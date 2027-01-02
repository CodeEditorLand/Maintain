//! # Provenance::Check::Verify::Certificate_Check_Identity: semantic cache identity of one canonical certificate check

/// Semantic cache identity of one canonical certificate check: the exact
/// certificate content digest, the Merkle roots of its current input and
/// output sections, the ledger row's producer/version/schema/certificate
/// authority and the checker's closed vocabulary. A changed certificate byte,
/// section row, authority field or checker version produces a different
/// identity, so only an unchanged passing outcome is reused.
pub(super) fn Fn(
	Row: &Spec::Struct,

	Cert: &Hosted::Derivation::Certificate,

	Text: &str,

	Session: &::Generator::Provenance::Digest::Session::Struct<'_>,

	Shard_Roots: &[(String, String)],
) -> Result<Hosted::Stage::Cache::Identity, String> {
	let Stage = "Maintain.Provenance.Certificate";

	let Name = Row.ID.as_str();

	let Content = Hosted::Digest::Bytes::Fn(Text.as_bytes());

	let Inputs = Session.Certificate_Section_Root(Cert, &Cert.Inputs);

	let Outputs = Session.Certificate_Section_Root(Cert, &Cert.Outputs);

	let Shards = Shard::Certificate_Shard_Digest(Shard_Roots, Cert);

	let Input = Hosted::Stage::Digest_Parts(&[
		"land.provenance-certificate-input/1",
		Content.as_str(),
		Inputs.as_str(),
		Outputs.as_str(),
		Shards.as_str(),
	]);

	let Owner = Hosted::Stage::Digest_Parts(&[
		"land.provenance-certificate-owner/1",
		Row.Producer.as_str(),
		Row.Version.as_str(),
		Row.Schema.as_str(),
		Row.Certificate.as_str(),
	]);

	let Generator = Hosted::Stage::Digest_Parts(&[
		"land.provenance-certificate-generator/1",
		Hosted::Certificate::Schema,
		Hosted::Derivation::MachineVersion,
		::Generator::Provenance::Contract::Domain_Version,
	]);

	let Configuration = crate::Validate::Incremental::Configuration_Digest(
		Stage,
		Name,
		&[
			("policy", Row.Policy.as_str()),
			("certificate_policy", Row.Certificate_Policy.as_str()),
		],
	);

	crate::Validate::Incremental::Identity_From_Digests(
		&crate::Validate::Incremental::Namespace_Of(Stage),
		Stage,
		Name,
		&Input,
		&Owner,
		&Generator,
		&Configuration,
	)
}

use crate::Provenance::Shard;

use super::Spec;
