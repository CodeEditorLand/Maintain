//! # Tools::TauriSurface::Surface::Artifacts: every artefact the generator renders from the repository's current sources.
//!
//! ## Contract
//!
//! - `Struct`: Every artefact the generator renders from the repository's current sources.
//! - `Type`: the canonical `ArtifactsKind` Container row; `As_Container` wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Every artefact the generator renders from the repository's current sources.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Repo-relative path -> expected text, in generation order.
	pub Files: Vec<(String, String)>,

	/// Registered commands in registration order.
	pub Commands: Vec<RegisteredCommand>,

	/// Required webview permissions -> reasons.
	pub Required: BBTreeMap<String, BBTreeSet<String>>,

	/// The parsed descriptor.
	pub Descriptor: Descriptor,

	/// Profile-exact security projections, one per resolved Land profile in
	/// profile-name order. Purely derived from the canonical profile features,
	/// the resolved handler registrations, the descriptor and the CSP.
	pub Profiles: Vec<ProfileProjection>,
}

// Canonical ConfigurationArtifacts Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	ArtifactsKind,
	"ConfigurationArtifacts",
	Struct,
	Columns = ["Files", "Commands", "Required", "Descriptor", "Profiles"]
);

/// Canonical Container row for one Artifacts.
pub type Type = Common::Notice::Row<ArtifactsKind>;

impl Struct {
	/// Wraps this Artifacts row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			String::from("ConfigurationArtifacts"),
			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;
use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface::Command::Row::RegisteredCommand::Struct as RegisteredCommand;
use crate::Tools::TauriSurface::Descriptor::Descriptor::Struct as Descriptor;
use crate::Tools::TauriSurface::Profile::Row::ProfileProjection::Struct as ProfileProjection;
