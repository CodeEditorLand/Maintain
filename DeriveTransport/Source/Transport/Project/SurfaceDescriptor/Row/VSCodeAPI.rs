//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Row::VSCodeAPI: build one canonical ExtensionAPI/VSCodeAPI SurfaceDescriptor row
//!
//! ## Contract
//!
//! - `Fn(Shape, Member, Name, Source, Provenance) ->
//!   Common::Surface::Descriptor::Struct`: builds one `ExtensionAPI` /
//!   `VSCodeAPI` row for one declared API endpoint through `Base::Fn`; routing
//!   classification (signature, plane, mechanism) stays with the typed
//!   `VSCodeAPI` projection.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Project::SurfaceDescriptor::Row`;
//!   the parent module owns the shared contract.

/// Build one canonical `ExtensionAPI` / `VSCodeAPI` SurfaceDescriptor row for
/// one declared API endpoint. Routing classification (signature, plane,
/// mechanism) is owned by the typed `VSCodeAPI` projection; this row owns the
/// canonical endpoint identity.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Shape: &str,

	Member: &str,

	Name: &str,

	Source: &str,

	Provenance: &str,
) -> Common::Surface::Descriptor::Struct {
	let mut Out = Base::Fn(
		Kind::Enum::ExtensionAPI,
		Pattern::Enum::Callback,
		Shape,
		Member,
		Provenance,
	);

	Out.TypeSignature = format!("vscode.{Shape}.{Name}");

	Out.Direction = "ClientToHost".to_string();

	Out.Codec = "Contract::CrossLanguage".to_string();

	Out.Owner = "Node".to_string();

	Out.ReplyPolicy = "Reply".to_string();

	Out.EffectPolicy = "None".to_string();

	Out.Guard = "OwnerGate".to_string();

	Out.SessionScope = "Session".to_string();

	Out.Capability = "TierExtensionAPI".to_string();

	Out.Tier = "Node".to_string();

	Out.Family = "VSCodeAPI".to_string();

	Out.Source = Source.to_string();

	Out.Tests = "Element/Maintain/Test/Codegen/TransportManifest".to_string();

	Out.State = State::Lifecycle::Enum::Described;

	Out.Implementation = State::Implementation::Enum::Stock;

	Out.Verification = State::Verification::Enum::Static;

	Out.Weight = 1;

	Out
}

use Common::Surface::{Kind, Pattern, State};

use super::Base;
