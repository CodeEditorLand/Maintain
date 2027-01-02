//! # StateAuthority::Model::Report::Output::Struct: the Output row

/// Typed output of the state-authority derivation.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub Schema: String,

	pub Domain: String,

	pub Version: String,

	pub GeneratedBy: String,

	pub Regen: String,

	pub DerivedFrom: DerivedFrom,

	pub Summary: Summary,

	pub SourceDigests: BBTreeMap<String, String>,

	pub Domains: Vec<DomainRow>,

	pub Digest: String,
}

use bbtree::unsync::BBTreeMap;

use crate::Model::Report::DerivedFrom::Struct::Struct as DerivedFrom;
use crate::Model::Report::DomainRow::Struct::Struct as DomainRow;
use crate::Model::Report::Summary::Struct::Struct as Summary;
