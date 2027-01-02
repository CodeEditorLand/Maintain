//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Row::Base: build one base SurfaceDescriptor row for a surface member
//!
//! ## Contract
//!
//! - `Fn(Surface_Kind, Pattern_Value, Shape, Member, Provenance) ->
//!   Common::Surface::Descriptor::Struct`: builds one descriptor row with the
//!   shared defaults (codec and reply policy from the pattern, `OwnerGate`,
//!   `StockRenderer`, `Described`/`Bridge`/`Static` state and `Weight` 1).
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Project::SurfaceDescriptor::Row`;
//!   the parent module owns the shared contract.

/// Build one base descriptor row for a surface member.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Surface_Kind: Kind::Enum,

	Pattern_Value: Pattern::Enum,

	Shape: &str,

	Member: &str,

	Provenance: &str,
) -> Common::Surface::Descriptor::Struct {
	let Codec = match Pattern_Value {
		Pattern::Enum::LocalOnly | Pattern::Enum::Derivation => "None",

		_ => "Hosted::Boundary",
	};

	Common::Surface::Descriptor::Struct {
		ID: Validate::Key(Surface_Kind, Shape, Member),

		Kind: Surface_Kind,

		Pattern: Pattern_Value,

		Shape: Shape.to_string(),

		Member: Member.to_string(),

		TypeSignature: String::new(),

		Direction: "Bidirectional".to_string(),

		Request: String::new(),

		Response: String::new(),

		Event: "None".to_string(),

		Stream: "None".to_string(),

		Handle: "None".to_string(),

		Key: "string".to_string(),

		Codec: Codec.to_string(),

		Owner: "StockRenderer".to_string(),

		ReplyPolicy: match Pattern_Value {
			Pattern::Enum::LocalOnly | Pattern::Enum::Derivation => "None",

			_ => "Reply",
		}
		.to_string(),

		EffectPolicy: "None".to_string(),

		Guard: "OwnerGate".to_string(),

		SessionScope: "Session".to_string(),

		Capability: String::new(),

		Tier: "Stock".to_string(),

		Provenance: Provenance.to_string(),

		Certificate: "Land.SurfaceDescriptor/1".to_string(),

		Tests: String::new(),

		Family: String::new(),

		Source: String::new(),

		State: State::Lifecycle::Enum::Described,

		Implementation: State::Implementation::Enum::Bridge,

		Verification: State::Verification::Enum::Static,

		Weight: 1,

		Tile: String::new(),

		Match: String::new(),

		Provider: "DefaultProvider".to_string(),

		RowState: "Descriptor".to_string(),
	}
}

use Common::Surface::{Kind, Pattern, State, Validate};
