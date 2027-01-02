//! # ContributionGraph::DCE: the derived liveness plan Rest consumes for build-time DCE
//!
//! ## Contract
//!
//! - `Plan::Fn(&Graph) -> Plan`: classifies every `High` `WorkbenchModule`
//!   prune candidate of the contribution graph into a typed row `{ Module,
//!   Compiled, Kind, Confidence, Disposition, Reason }` with the graph-provable
//!   keep rules (`required-entry`, `imported-by-workbench-module`, `reachable`,
//!   `no-fact-reference`, `extension-contributed`, `unsupported-module-path`).
//!   A row that survives every graph rule is a `Candidate`: the graph says no
//!   workbench entry reaches it, but only the compiled tree can say whether the
//!   sessions window, the extension host, the standalone editor or a boot entry
//!   imports it.
//! - `Plan::Digest` is the SHA-256 of the canonical row lines; identical graphs
//!   render identical plans.
//! - `Render::Rust(&Plan) -> String`: renders the deterministic typed Rust
//!   table `Element/Rest/Configuration/Generated/ContributionLiveness.rs`,
//!   compiled into Rest (`Disable::Liveness::Table`) so Rest consumes typed
//!   constants without depending on Maintain.
//! - `Plan::Validate(&Plan) -> Result<(), String>`: structural invariants checked
//!   before the generated table is written.
//! - `Output_Path`, `Table(Root)` and `Emit(Root)`: derive the plan from the
//!   graph facts and compiled profile descriptors, validate it, render the
//!   table and write `Element/Rest/Configuration/Generated/ContributionLiveness.rs`
//!   write-if-changed.
//! - Ownership: GeneratorRegistry row `Maintain.ContributionGraph` owns the
//!   output (`Regen = "cargo run -q -p Maintain -- ContributionGraph Emit"`,
//!   `Gate = "derivations"`); the table is a bounded compile-time projection
//!   (packed shared string pool + positional columns, High candidates only)
//!   compiled into Rest by `Disable::Liveness::Table`. There is no
//!   `Store::Derived` kind or runtime redb reader for the plan; Rest's guard
//!   runs per compiled tree at build time and `Plan` is bound to the graph and
//!   profile digests, so this stays a generated compile-time table.
//!
//! ## Limits
//!
//! - The contribution graph only walks `workbench.common/desktop/web.main.ts`.
//!   `vs/sessions/**`, `vs/workbench/api/common/extHost*`,
//!   `vs/editor/standalone/**` and `vs/workbench/browser/web.factory.ts` are
//!   reachable from other shipped entries and therefore stay `Candidate` here;
//!   Rest's build-time importer guard (`Disable::Liveness::Guard`) is the
//!   authority that keeps them.
//! - The plan never deletes or rewrites a module; it only feeds Rest's opt-in
//!   `LAND_CONTRIBUTION_DCE` pass, which blanks a module through `Disable::Fn`
//!   only after the guard proves no compiled module imports or references it.
//! - No hand-authored module list: rows come from `Graph.PruneCandidates`.

/// The typed plan and its graph-provable classification rules.
pub mod Plan;

/// The deterministic Rust table renderer consumed by Rest.
pub mod Render;

/// Repository-relative path of the generated Rest liveness table.
pub const Output_Path: &str =
	"Element/Rest/Configuration/Generated/ContributionLiveness.rs";

/// Derive the liveness plan and render the Rest Rust table for `Root`.
pub fn Table(Root: &Path) -> Result<String, String> {
	let Facts = ::ContributionGraph::Facts::Fn(Root)?;

	let Profiles = super::Liveness::Profiles();

	let Computed = super::Compute::Fn(&Facts, &Profiles);

	let Derived = Plan::Fn(&Computed.Graph);

	Plan::Validate(&Derived)?;

	Ok(Render::Rust(&Derived))
}

/// Derive and write the generated Rest liveness table; answers whether it changed.
pub fn Emit(Root: &Path) -> Result<bool, String> {
	let Text = Table(Root)?;

	Hosted::File::Writes::WriteChangedBytes::Fn(&Root.join(Output_Path), Text.as_bytes())
}

use std::path::Path;
