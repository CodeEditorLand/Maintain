//! # StateAuthority::Model::Fact::CocoonOwnership::Kind: canonical Container kind for one CocoonOwnership row

// Canonical CocoonOwnership Container kind (`Body = CocoonOwnership`).
Common::Define_Notice_Kind!(
	Kind,
	"StateAuthorityCocoonOwnership",
	super::Struct::Struct,
	Columns = ["Source", "Set", "Methods", "MethodNames", "Present"],
	Validate = super::Validate::Fn
);
