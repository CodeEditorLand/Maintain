//! # StateAuthority::Model::Fact::ServiceUpstream::Kind: canonical Container kind for one ServiceUpstream row

// Canonical ServiceUpstream Container kind (`Body = ServiceUpstream`).
Common::Define_Notice_Kind!(
	Kind,
	"StateAuthorityServiceUpstream",
	super::Struct::Struct,
	Columns = ["Table", "ID", "Symbol", "Module", "Line", "SourceSHA256"],
	Validate = super::Validate::Fn
);
