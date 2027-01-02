//! # StateAuthority::Model::Report::DomainRow::Kind: canonical Container kind for one DomainRow row

// Canonical DomainRow Container kind (`Body = DomainRow`).
Common::Define_Notice_Kind!(
	Kind,
	"StateAuthorityDomainRow",
	super::Struct::Struct,
	Columns = [
		"Domain",
		"Authority",
		"Services",
		"CocoonOwnership",
		"Projections",
		"Channels",
		"DomMirrors",
		"RemovedSymbols",
		"Mirrors",
		"InstallSites"
	],
	Validate = super::Validate::Fn
);
