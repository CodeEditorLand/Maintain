//! # StateAuthority::Model::Fact::GateFact::Kind: canonical Container kind for one GateFact row

// Canonical GateFact Container kind (`Body = GateFact`).
Common::Define_Notice_Kind!(
	Kind,
	"StateAuthorityGateFact",
	super::Struct::Struct,
	Columns = ["Symbol", "Expression", "Present", "NativeRPC"],
	Validate = super::Validate::Fn
);
