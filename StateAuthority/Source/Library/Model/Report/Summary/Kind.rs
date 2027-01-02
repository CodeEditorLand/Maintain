//! # StateAuthority::Model::Report::Summary::Kind: canonical Container kind for one Summary row

// Canonical state-authority summary Container kind (`Body = Summary`).
Common::Define_Notice_Kind!(
	Kind,
	"StateAuthoritySummary",
	super::Struct::Struct,
	Columns = [
		"Domains",
		"Deleted",
		"Gated",
		"Pending",
		"ReportOnly",
		"UpstreamLanguageMethods",
		"UpstreamDiagnosticsMethods",
		"UpstreamDecorationMethods"
	]
);
