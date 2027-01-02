//! # StateAuthority::Model::Report::DomainRow::Struct: the DomainRow row

/// One domain row of the state-authority matrix.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	pub Domain: String,

	pub Authority: String,

	pub Services: Vec<ServiceFact>,

	pub CocoonOwnership: Option<CocoonOwnership>,

	pub Projections: Vec<Projection>,

	pub Channels: Vec<String>,

	pub DomMirrors: Vec<DomMirror>,

	pub RemovedSymbols: Vec<RemovedSymbol>,

	pub Mirrors: Vec<Mirror>,

	pub InstallSites: Vec<InstallSite>,
}

use crate::Model::Entry::DomMirror::Struct::Struct as DomMirror;
use crate::Model::Entry::InstallSite::Struct::Struct as InstallSite;
use crate::Model::Entry::Mirror::Struct::Struct as Mirror;
use crate::Model::Entry::RemovedSymbol::Struct::Struct as RemovedSymbol;
use crate::Model::Fact::CocoonOwnership::Struct::Struct as CocoonOwnership;
use crate::Model::Fact::Projection::Struct::Struct as Projection;
use crate::Model::Fact::ServiceFact::Struct::Struct as ServiceFact;
