//! # StateAuthority::Model::Entry::Mirror::Kind: canonical Container kind for one Mirror row

// Canonical Mirror Container kind (`Body = Mirror`).
Common::Define_Notice_Kind!(
	Kind,
	"StateAuthorityMirror",
	super::Struct::Struct,
	Columns = ["Path", "Symbol", "Status"],
	Validate = super::Validate::Fn
);
