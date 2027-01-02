//! # StateAuthority::Model::Entry::DomMirror::Kind: canonical Container kind for one DomMirror row

// Canonical DomMirror Container kind (`Body = DomMirror`).
Common::Define_Notice_Kind!(
	Kind,
	"StateAuthorityDomMirror",
	super::Struct::Struct,
	Columns = ["Channel", "DomEvent"],
	Validate = super::Validate::Fn
);
