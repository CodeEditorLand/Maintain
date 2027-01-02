//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Store::DerivedRows: project descriptor rows to Store::Derived surface descriptor rows
//!
//! ## Contract
//!
//! - `Fn(Rows, Measured, Source_Digest) ->
//!   Result<Vec<Store::Derived::Row::DerivedRowType>, String>`: one `Container`
//!   row per descriptor row (through `TextColumn::Fn`/`UnsignedColumn::Fn`),
//!   one `Summary` measurement row, the universal Graph edge rows (`RowKind =
//!   "Edge"`) and one `GraphSummary` row through
//!   `SurfaceGraph::Edges`/`SurfaceGraph::Derived_Rows`.
//! - `MUST` project only the measured rows and `SurfaceGraph` edges; no values
//!   are authored here.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Store`; the
//!   parent module owns the shared contract.

/// Project descriptor rows to `Store::Derived::Kind::SurfaceDescriptor` rows
/// plus one `Summary` measurement row and the universal Graph edge rows
/// (`RowKind = "Edge"`) plus one `GraphSummary` row.
pub fn Fn(
	Rows: &[Common::Notice::SurfaceDescriptor],

	Measured: &Measurement::Struct,

	Source_Digest: &str,
) -> Result<Vec<Store::Derived::Row::DerivedRowType>, String> {
	let Provenance = "Maintain.Codegen.Transport@SurfaceDescriptor/1";

	let mut Out: Vec<Store::Derived::Row::DerivedRowType> =
		Vec::with_capacity(Rows.len() + 1);

	for Row in Rows {
		let Body = &Row.Body;

		let Values = vec![
			TextColumn::Fn("Capability", &Body.Capability),
			TextColumn::Fn("Certificate", &Body.Certificate),
			TextColumn::Fn("Codec", &Body.Codec),
			TextColumn::Fn("Direction", &Body.Direction),
			TextColumn::Fn("EffectPolicy", &Body.EffectPolicy),
			TextColumn::Fn("Event", &Body.Event),
			TextColumn::Fn("Family", &Body.Family),
			TextColumn::Fn("Guard", &Body.Guard),
			TextColumn::Fn("Handle", &Body.Handle),
			TextColumn::Fn("ID", &Row.NoticeID),
			TextColumn::Fn("Implementation", Body.Implementation.As_Str()),
			TextColumn::Fn("Key", &Body.Key),
			TextColumn::Fn("Kind", Body.Kind.As_Str()),
			TextColumn::Fn("Match", &Body.Match),
			TextColumn::Fn("Member", &Body.Member),
			TextColumn::Fn("Owner", &Body.Owner),
			TextColumn::Fn("Pattern", Body.Pattern.As_Str()),
			TextColumn::Fn("Provider", &Body.Provider),
			TextColumn::Fn("Provenance", &Body.Provenance),
			TextColumn::Fn("ReplyPolicy", &Body.ReplyPolicy),
			TextColumn::Fn("Request", &Body.Request),
			TextColumn::Fn("Response", &Body.Response),
			TextColumn::Fn("RowKind", "Descriptor"),
			TextColumn::Fn("RowState", &Body.RowState),
			TextColumn::Fn("SessionScope", &Body.SessionScope),
			TextColumn::Fn("Shape", &Body.Shape),
			TextColumn::Fn("Source", &Body.Source),
			TextColumn::Fn("State", Body.State.As_Str()),
			TextColumn::Fn("Stream", &Body.Stream),
			TextColumn::Fn("Tests", &Body.Tests),
			TextColumn::Fn("Tier", &Body.Tier),
			TextColumn::Fn("Tile", &Body.Tile),
			TextColumn::Fn("TypeSignature", &Body.TypeSignature),
			TextColumn::Fn("Verification", Body.Verification.As_Str()),
			UnsignedColumn::Fn("Weight", u64::from(Body.Weight)),
		];

		Out.push(Store::Derived::Row::DerivedRowType {
			Kind: Store::Derived::Kind::DerivedKindEnum::Container,
			Key: Row.NoticeID.clone(),
			Values,
			Provenance: Provenance.to_string(),
			Source_Digest: Source_Digest.to_string(),
		});
	}

	Out.push(Store::Derived::Row::DerivedRowType {
		Kind: Store::Derived::Kind::DerivedKindEnum::Container,
		Key: String::from("Summary"),
		Values: vec![
			UnsignedColumn::Fn("Disabled", Measured.Disabled.Value()),
			UnsignedColumn::Fn(
				"MissingOrStub",
				Measured.Missing_Or_Stub as u64,
			),
			TextColumn::Fn("RowKind", "Summary"),
			TextColumn::Fn(
				"SupportScore",
				&format!("{:.2}", Measured.Support_Score.Value()),
			),
			UnsignedColumn::Fn("Total", Measured.Total as u64),
			UnsignedColumn::Fn("Weight", Measured.Weight.Value()),
		],
		Provenance: Provenance.to_string(),
		Source_Digest: Source_Digest.to_string(),
	});

	let Edges = SurfaceGraph::Edges(Rows)?;

	Out.extend(SurfaceGraph::Derived_Rows(&Edges, Source_Digest));

	Ok(Out)
}

use Common::Surface::Measurement;

use super::{super::super::SurfaceGraph, TextColumn, UnsignedColumn};
