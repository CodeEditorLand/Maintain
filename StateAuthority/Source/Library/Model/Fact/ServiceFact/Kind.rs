//! # StateAuthority::Model::Fact::ServiceFact::Kind: canonical Container kind for one ServiceFact row

// Canonical ServiceFact Container kind (`Body = ServiceFact`).
Common::Define_Notice_Kind!(
	Kind,
	"StateAuthorityServiceFact",
	super::Struct::Struct,
	Columns = ["BagKey", "Present", "Upstream"],
	Validate = super::Validate::Fn
);
