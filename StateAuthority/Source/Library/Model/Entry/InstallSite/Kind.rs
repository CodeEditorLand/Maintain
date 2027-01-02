//! # StateAuthority::Model::Entry::InstallSite::Kind: canonical Container kind for one InstallSite row

// Canonical InstallSite Container kind (`Body = InstallSite`).
Common::Define_Notice_Kind!(
	Kind,
	"StateAuthorityInstallSite",
	super::Struct::Struct,
	Columns = ["Path", "Symbol", "NativeGatePresent"],
	Validate = super::Validate::Fn
);
