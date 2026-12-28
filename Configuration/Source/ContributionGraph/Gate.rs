//! # ContributionGraph::Gate: freshness and invariant gate
//!
//! ## Contract
//!
//! - `Check(<LandRoot>) -> Result<(), String>`: derives the graph fresh through
//!   the shared machine, verifies the digest, schema, table counts and absence
//!   of error findings, then byte-compares every generated artifact with its
//!   committed file. Refuses stale or missing artifacts with a message naming
//!   the path and the regeneration call.
//! - Refuses a graph whose `Counts` disagree with its table lengths (mechanism:
//!   explicit comparisons).
//!
//! ## Limits
//!
//! - Reads only; never writes generated files (mechanism: `std::fs::read`).
//! - Warnings (unresolved command references, orphan review candidates) do not
//!   fail the gate; only `Error` findings do.

use std::path::Path;

use super::{
	Compute,
	Derive::{Domain, Input},
	Model::Graph,
	Render,
};

fn Invariants(Graph:&Graph) -> Result<(), String> {
	if Graph.Schema != "Land.ContributionGraph/1" {
		return Err(format!(
			"contribution graph schema `{}` is not Land.ContributionGraph/1",
			Graph.Schema
		));
	}

	let Expected = Compute::Digest_Of(Graph);

	if Expected != Graph.Digest {
		return Err(format!(
			"contribution graph digest mismatch: recorded {} != computed {Expected}",
			Graph.Digest
		));
	}

	let Counts = &Graph.Counts;

	for (Name, Actual, Expected) in [
		("Commands", Counts.Commands, Graph.Commands.len()),
		("Menus", Counts.Menus, Graph.Menus.len()),
		("Keybindings", Counts.Keybindings, Graph.Keybindings.len()),
		(
			"ExtensionPoints",
			Counts.ExtensionPoints,
			Graph.ExtensionPoints.len(),
		),
		("Configurations", Counts.Configurations, Graph.Configurations.len()),
		("Views", Counts.Views, Graph.Views.len()),
		("ViewContainers", Counts.ViewContainers, Graph.ViewContainers.len()),
		("ContextKeys", Counts.ContextKeys, Graph.ContextKeys.len()),
		("APIProposals", Counts.APIProposals, Graph.APIProposals.len()),
		(
			"ActivationEvents",
			Counts.ActivationEvents,
			Graph.ActivationEvents.len(),
		),
		(
			"ExtensionDependencies",
			Counts.ExtensionDependencies,
			Graph.ExtensionDependencies.len(),
		),
		("Languages", Counts.Languages, Graph.Languages.len()),
		("Grammars", Counts.Grammars, Graph.Grammars.len()),
		("Themes", Counts.Themes, Graph.Themes.len()),
		("Extensions", Counts.Extensions, Graph.Extensions.len()),
		(
			"WorkbenchModules",
			Counts.WorkbenchModules,
			Graph.WorkbenchModules.len(),
		),
		("Edges", Counts.Edges, Graph.Edges.len()),
		("Orphans", Counts.Orphans, Graph.Orphans.len()),
		(
			"PruneCandidates",
			Counts.PruneCandidates,
			Graph.PruneCandidates.len(),
		),
		("Profiles", Counts.Profiles, Graph.Liveness.len()),
	] {
		if Actual != Expected {
			return Err(format!(
				"contribution graph count {Name} = {Actual} but the table has {Expected} rows"
			));
		}
	}

	for Row in &Graph.Orphans {
		if Row.ID.is_empty() || Row.Kind.is_empty() {
			return Err(String::from(
				"contribution graph has an orphan without kind or id",
			));
		}
	}

	for Row in &Graph.PruneCandidates {
		if Row.Confidence != "High" && Row.Confidence != "Review" {
			return Err(format!(
				"contribution prune candidate {} has unknown confidence `{}`",
				Row.ID, Row.Confidence
			));
		}
	}

	// The derived liveness table Rest compiles in (`Disable::Liveness::Table`)
	// must stay structurally valid: High workbench-module rows only, strictly
	// sorted, with counts and digest agreeing with the rows.
	let Plan = super::DCE::Plan::Fn(Graph);

	super::DCE::Plan::Validate(&Plan)?;

	Ok(())
}

/// Check that the committed contribution graph artifacts are fresh and valid.
pub fn Check(Root:&Path) -> Result<(), String> {
	let Outcome = super::Derive::Derive(Root).map_err(|Why| Why.to_string())?;

	Invariants(&Outcome.Value)?;

	if super::Generated::Table::DIGEST != Outcome.Value.Digest {
		return Err(format!(
			"compiled contribution table digest {} != fresh {}; regenerate ContributionGraph.rs",
			super::Generated::Table::DIGEST,
			Outcome.Value.Digest
		));
	}

	if super::Generated::Table::COUNTS.Commands != Outcome.Value.Counts.Commands
		|| super::Generated::Table::COUNTS.Profiles
			!= Outcome.Value.Counts.Profiles
	{
		return Err(String::from(
			"compiled contribution table counts disagree with the fresh graph",
		));
	}

	for Each in &Outcome.Findings {
		if Each.Severity == Hosted::Derivation::Severity::Error {
			return Err(format!(
				"contribution graph finding {}: {}",
				Each.Code, Each.Message
			));
		}
	}

	let Input = Input::New(Root);

	for Artifact in Render::Artifacts(&Input, &Outcome.Value) {
		let Existing = std::fs::read(&Artifact.Path).map_err(|Why| {
			format!(
				"contribution graph artifact {} is missing ({Why}); run `Maintain ContributionGraph Emit` or `Hosted::Derivation::Machine::Emit::<ContributionGraph::Derive::Domain>`",

				Artifact.Path.display()
			)
		})?;

		if Existing.as_slice() != Artifact.Text.as_bytes() {
			return Err(format!(
				"contribution graph artifact {} is stale ({} committed bytes, {} fresh bytes); run `Maintain ContributionGraph Emit` or `Hosted::Derivation::Machine::Emit::<ContributionGraph::Derive::Domain>`",
				Artifact.Path.display(),
				Existing.len(),
				Artifact.Text.len()
			));
		}
	}

	Ok(())
}

/// Derive and check the invariants without comparing committed files.
pub fn Validate(Root:&Path) -> Result<Graph, String> {
	let Outcome = super::Derive::Derive(Root).map_err(|Why| Why.to_string())?;

	Invariants(&Outcome.Value)?;

	Ok(Outcome.Value)
}
