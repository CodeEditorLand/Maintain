//! # ContributionGraph::Gate: freshness and invariant gate
//!
//! ## Contract
//!
//! - `Check(<LandRoot>) -> Result<(), String>`: derives the graph fresh through
//!   the shared machine, verifies the digest, schema, table counts and the
//!   compiled table agreement, then hands one
//!   `Hosted::Derivation::Drift::Declaration::Struct` to the shared drift engine: the
//!   generated artifacts, owned output scopes, derivation error findings and
//!   the certificate check through `Hosted::Provenance::Emit`, with the shared
//!   `Provenance::Digest::Certificate::Resolve_Certificate_Row::Fn` resolver for store-backed
//!   certificate inputs, are verified in one place with the exact regeneration
//!   call.
//! - Refuses a graph whose `Counts` disagree with its table lengths (mechanism:
//!   explicit comparisons).
//!
//! ## Limits
//!
//! - Reads only; never writes generated files (mechanism: `std::fs::read`).
//! - Warnings (unresolved command references, orphan review candidates) do not
//!   fail the gate; only `Error` findings do.

use std::path::Path;

use ::ContributionGraph::Model::Graph;

use super::{Compute, Derive::Input, Render};

fn Invariants(Graph: &Graph) -> Result<(), String> {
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
pub fn Check(Root: &Path) -> Result<(), String> {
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

	let Input = Input::New(Root);

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Maintain ContributionGraph",
		Render::Domain_Version,
		Render::Domain_ID,
		"cargo run -q -p Maintain -- ContributionGraph Emit",
	);

	crate::Validate::Certificate::Verify_With(
		&Hosted::Derivation::Drift::Declaration::Struct::New(Root, &Generator)
			.With_Label("contribution graph artifact")
			.With_Outputs(Render::Artifacts(&Input, &Outcome.Value))
			.With_Scopes(&[
				"Element/Maintain/Configuration/Generated/ContributionGraph*",
				"Element/Rest/Configuration/Generated/ContributionLiveness.*",
				".config/land/generated/contribution-graph",
			])
			.With_Findings(&Outcome.Findings)
			.With_Certificate(Render::Certificate_Path)
			.With_Fresh_Certificate(Outcome.Certificate.clone()),
		::Generator::Provenance::Digest::Certificate::Resolve_Certificate_Row::Fn(
			&Outcome.Certificate,
			Root,
		),
	)
	.Into_Result()
}

/// Derive and check the invariants without comparing committed files.
pub fn Validate(Root: &Path) -> Result<Graph, String> {
	let Outcome = super::Derive::Derive(Root).map_err(|Why| Why.to_string())?;

	Invariants(&Outcome.Value)?;

	Ok(Outcome.Value)
}
