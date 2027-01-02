//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Render::ColumnNames: the stable typed projection column order
//!
//! ## Contract
//!
//! - `Const: &[&str]`: the ordered 33 projection column names shared by both
//!   renderers.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Render`; the
//!   parent module owns the shared contract.

/// The typed projection column names in stable order.
pub(in crate::Transport::Project::SurfaceDescriptor) const Const: &[&str] = &[
	"ID",
	"Kind",
	"Pattern",
	"Shape",
	"Member",
	"TypeSignature",
	"Direction",
	"Request",
	"Response",
	"Event",
	"Stream",
	"Handle",
	"Key",
	"Codec",
	"Owner",
	"ReplyPolicy",
	"EffectPolicy",
	"Guard",
	"SessionScope",
	"Capability",
	"Tier",
	"Provenance",
	"Certificate",
	"Tests",
	"Family",
	"Source",
	"State",
	"Implementation",
	"Verification",
	"Tile",
	"Match",
	"Provider",
	"RowState",
];
