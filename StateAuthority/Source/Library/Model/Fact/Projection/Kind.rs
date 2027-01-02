//! # StateAuthority::Model::Fact::Projection::Kind: canonical Container kind for one Projection row

// Canonical Projection Container kind (`Body = Projection`).
Common::Define_Notice_Kind!(
	Kind,
	"StateAuthorityProjection",
	super::Struct::Struct,
	Columns = ["Component", "Path", "Role", "Gate", "TaskOwnerPredicate"],
	Validate = super::Validate::Fn
);
