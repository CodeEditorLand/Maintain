//! # Registry::Ledger: the owned in-memory generation-ledger view
//!
//! ## Contract
//!
//! - `Struct`: the `Land.Generation/1` ledger shape (`Schema`, `Owners`,
//!   `Generators`, `Artifacts`, `Findings`, `Overlaps`, `SpliceAllow`) built
//!   directly from the typed `Registry` tables.
//! - `Fn()`: builds the view from `Registry::{Generation_Schema, Owners,
//!   Generators, Derivations, Other_Artifacts, Findings, Overlaps,
//!   Splice_Allow}`; artifacts are ordered by `Artifact_Order`/`Order`. No file
//!   read and no serde round-trip.
//!
//! ## Limits
//!
//! - A read-only in-memory view; the typed tables stay the single owner and
//!   `Registry::Projection` publishes the derived rows for cross-Element
//!   consumers.

pub mod Owner;

pub mod Row;

pub mod Artifact;

pub mod Finding;

/// The generation ledger view built from the typed registry tables.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Struct {
	/// Ledger schema (`Land.Generation/1`).
	pub Schema:String,

	/// The owner rows.
	pub Owners:Vec<Owner::Struct>,

	/// The generator rows.
	pub Generators:Vec<Row::Struct>,

	/// Declared artifact families that are not discovered from a generator
	/// scan.
	pub Artifacts:Vec<Artifact::Struct>,

	/// Report-mode overlap findings.
	pub Findings:Vec<Finding::Struct>,

	/// Output paths whose duplicate producer is allowlisted in report mode.
	pub Overlaps:Vec<String>,

	/// Sources whose splice calls are allowlisted.
	pub SpliceAllow:Vec<String>,
}

/// Build the generation-ledger view from the typed registry tables.
pub fn Fn() -> Struct {
	let mut Artifacts:Vec<(u8, &Ledger_Row)> = Vec::new();

	for Each in ::Generator::Registry::Derivations() {
		if Each.Section == Section::Artifacts {
			if let Some(Order) = Each.Artifact_Order {
				Artifacts.push((Order, &Each.Ledger));
			}
		}
	}

	for Each in ::Generator::Registry::Other_Artifacts() {
		Artifacts.push((Each.Order, &Each.Ledger));
	}

	Artifacts.sort_by_key(|(Order, _)| *Order);

	Struct {
		Schema: ::Generator::Registry::Generation_Schema.to_string(),

		Owners: ::Generator::Registry::Owners()
			.iter()
			.map(|Value| {
				Owner::Struct {
					Name:Value.Name.to_string(),

					Root:Value.Root.to_string(),

					Provides:Value
						.Provides
						.iter()
						.map(|Each| (*Each).to_string())
						.collect(),
				}
			})
			.collect(),

		Generators: ::Generator::Registry::Generators()
			.iter()
			.map(|Value| {
				Row::Struct {
					ID:Value.ID.to_string(),

					Owner:Value.Owner.to_string(),

					Producer:Value.Producer.to_string(),

					Source:Value.Source.to_string(),

					Version:Value.Version.to_string(),

					Schema:Value.Schema.to_string(),

					Certificate:Value.Certificate.to_string(),

					Regen:Value.Regen.to_string(),

					Policy:Value.Policy.to_string(),

					CertificatePolicy:Value.Certificate_Policy.to_string(),

					Status:Value.Status.to_string(),

					Model:Value.Model.to_string(),

					Inputs:Value
						.Inputs
						.iter()
						.map(|Each| (*Each).to_string())
						.collect(),

					Outputs:Value
						.Outputs
						.iter()
						.map(|Each| (*Each).to_string())
						.collect(),

					Renderer:Value.Renderer.to_string(),

					Effect:Value.Effect.to_string(),

					Gate:Value.Gate.to_string(),
				}
			})
			.collect(),

		Artifacts:Artifacts
			.into_iter()
			.map(|(_, Value)| {
				Artifact::Struct {
					ID:Value.ID.to_string(),

					Domain:Value.Domain.to_string(),

					Producer:Value.Producer.to_string(),

					Source:Value.Source.to_string(),

					Version:Value.Version.to_string(),

					Schema:Value.Schema.to_string(),

					Certificate:Value.Certificate.to_string(),

					Inputs:Value
						.Inputs
						.iter()
						.map(|Each| (*Each).to_string())
						.collect(),

					Outputs:Value
						.Outputs
						.iter()
						.map(|Each| (*Each).to_string())
						.collect(),

					Regen:Value.Regen.to_string(),

					Policy:Value.Policy.to_string(),

					CertificatePolicy:Value.Certificate_Policy.to_string(),

					Gate:Value.Gate.to_string(),
				}
			})
			.collect(),

		Findings: ::Generator::Registry::Findings()
			.iter()
			.map(|Value| {
				Finding::Struct {
					ID:Value.ID.to_string(),

					Mode:Value.Mode.to_string(),

					Detail:Value.Detail.to_string(),

					Writers:Value
						.Writers
						.iter()
						.map(|Each| (*Each).to_string())
						.collect(),
				}
			})
			.collect(),

		Overlaps: ::Generator::Registry::Overlaps()
			.iter()
			.map(|Each| (*Each).to_string())
			.collect(),

		SpliceAllow: ::Generator::Registry::Splice_Allow()
			.iter()
			.map(|Each| (*Each).to_string())
			.collect(),
	}
}

use ::Generator::Registry::{Ledger_Row, Section};
