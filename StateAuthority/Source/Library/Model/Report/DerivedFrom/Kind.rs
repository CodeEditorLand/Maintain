//! # StateAuthority::Model::Report::DerivedFrom::Kind: canonical Container kind for one DerivedFrom row

// Canonical DerivedFrom Container kind (`Body = DerivedFrom`).
Common::Define_Notice_Kind!(
	Kind,
	"StateAuthorityDerivedFrom",
	super::Struct::Struct,
	Columns =
		["UpstreamServices", "CocoonOwnershipPolicy", "SkyBridgeDirectory"],
	Validate = super::Validate::Fn
);
