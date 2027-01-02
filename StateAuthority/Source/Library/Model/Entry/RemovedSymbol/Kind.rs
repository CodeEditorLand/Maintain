//! # StateAuthority::Model::Entry::RemovedSymbol::Kind: canonical Container kind for one RemovedSymbol row

// Canonical RemovedSymbol Container kind (`Body = RemovedSymbol`).
Common::Define_Notice_Kind!(
	Kind,
	"StateAuthorityRemovedSymbol",
	super::Struct::Struct,
	Columns = ["Symbol", "Absent"],
	Validate = super::Validate::Fn
);
