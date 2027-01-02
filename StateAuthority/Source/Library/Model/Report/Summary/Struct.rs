//! # StateAuthority::Model::Report::Summary::Struct: the Summary row

/// Row counts of the matrix.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub Domains: usize,

	pub Deleted: usize,

	pub Gated: usize,

	pub Pending: usize,

	pub ReportOnly: usize,

	pub UpstreamLanguageMethods: usize,

	pub UpstreamDiagnosticsMethods: usize,

	pub UpstreamDecorationMethods: usize,
}
