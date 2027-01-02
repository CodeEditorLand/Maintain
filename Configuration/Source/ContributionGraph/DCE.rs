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
//! - `Plan::Validate(&Plan) -> Result<(), String>`: structural invariants used
//!   by `Gate::Check`.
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
