//! # StateAuthority::Model::Report::Output::Kind: canonical Container kind for one Output row

// Canonical state-authority output Container kind (`Body = Output`).
Common::Define_Notice_Kind!(
	Kind,
	"StateAuthorityOutput",
	super::Struct::Struct,
	Columns = [
		"Schema",
		"Domain",
		"Version",
		"GeneratedBy",
		"Regen",
		"DerivedFrom",
		"Summary",
		"SourceDigests",
		"Domains",
		"Digest"
	],
	Validate = super::Validate::Fn
);
