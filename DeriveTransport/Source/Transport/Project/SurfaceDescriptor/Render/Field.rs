//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Render::Field: read one typed projection field of a descriptor row
//!
//! ## Contract
//!
//! - `Fn(Row, Name) -> &str`: the typed field value for one projection column
//!   name, or empty when unknown.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Render`; the
//!   parent module owns the shared contract.

/// Read one typed projection field from a descriptor row.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn<'a>(
	Row: &'a Common::Notice::SurfaceDescriptor,

	Name: &str,
) -> &'a str {
	let Body = &Row.Body;

	match Name {
		"ID" => &Row.NoticeID,

		"Kind" => Body.Kind.As_Str(),

		"Pattern" => Body.Pattern.As_Str(),

		"Shape" => &Body.Shape,

		"Member" => &Body.Member,

		"TypeSignature" => &Body.TypeSignature,

		"Direction" => &Body.Direction,

		"Request" => &Body.Request,

		"Response" => &Body.Response,

		"Event" => &Body.Event,

		"Stream" => &Body.Stream,

		"Handle" => &Body.Handle,

		"Key" => &Body.Key,

		"Codec" => &Body.Codec,

		"Owner" => &Body.Owner,

		"ReplyPolicy" => &Body.ReplyPolicy,

		"EffectPolicy" => &Body.EffectPolicy,

		"Guard" => &Body.Guard,

		"SessionScope" => &Body.SessionScope,

		"Capability" => &Body.Capability,

		"Tier" => &Body.Tier,

		"Provenance" => &Body.Provenance,

		"Certificate" => &Body.Certificate,

		"Tests" => &Body.Tests,

		"Family" => &Body.Family,

		"Source" => &Body.Source,

		"State" => Body.State.As_Str(),

		"Implementation" => Body.Implementation.As_Str(),

		"Verification" => Body.Verification.As_Str(),

		"Tile" => &Body.Tile,

		"Match" => &Body.Match,

		"Provider" => &Body.Provider,

		"RowState" => &Body.RowState,

		_ => "",
	}
}
