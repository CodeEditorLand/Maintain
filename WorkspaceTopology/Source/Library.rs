//! # WorkspaceTopology: one typed owner for packages, crates, edges, exports and aliases
//!
//! ## Contract
//!
//! - `Owner`: the one authored topology: npm workspace packages, their internal
//!   export maps and internal dependency edges, published internal pins kept
//!   verbatim, the projected `compilerOptions.paths` maps and the source-alias
//!   blocks; workspace-dependency membership derives from root `Cargo.toml`.
//! - `Collect::Build`: materialises the authored declarations, discovers the
//!   Cargo workspace members and their internal dependency edges from the
//!   manifests, projects root `[workspace] members` and internal
//!   `[workspace.dependencies]` entries, and audits every checked-in manifest
//!   for drift.
//! - Root `[workspace]` membership and exclusion parsing is owned by
//!   `Hosted::Workspace`; `Collect` consumes it through
//!   `Hosted::Workspace::Read` and `Hosted::Workspace::Excludes` rather than
//!   duplicating the manifest filter.
//! - `Splice`: JSON member and marked-block section splicing that keeps every
//!   external dependency entry, key order and authored comment byte-identical.
//! - `Render`: deterministic owned manifest-section text.
//! - `Emit`: write-if-changed projection of the owned manifest sections;
//!   `Emit::Check` reports stale manifests without writing.
//! - `Check`: drift gate failing on any export, dependency, tsconfig path,
//!   source-alias, Cargo member/dependency or crate-edge drift;
//!   `Check::Validate` is the `Validate::Registry` adapter.
//! - `Domain`: `Hosted::Derivation::Domain` adapter
//!   (`Maintain.WorkspaceTopology`).
//!
//! ## Limits
//!
//! - Crate manifests stay authored for dependency features/optional flags; only
//!   root workspace member and internal dependency references are projected.
//!   External dependency versions and entries are never touched.
//! - Registration is one row set in `Registry`: the
//!   `Maintain.WorkspaceTopology` derivation, the `WorkspaceTopologyCheck`
//!   gate, the `workspace-topology` validator and the `WorkspaceTopology` CLI
//!   verb, paired with one `Derivation::Catalog` behaviour.
//!   `Build::Driver::Derive::Fn` emits it through `Catalog::All()` and
//!   `Gate::Derivation::Fn` runs the gate, so the topology is integral to the
//!   normal build.
//! - Checked-in manifest/alias drift is enforced by `Check::Fn` and the
//!   generated-output freshness gate;
//!   `Tests::Discovered_Crates_Expose_Internal_Members_And_Edges` proves
//!   crate/dependency/edge discovery invariants without a source-text drift
//!   test.

pub mod Check;

pub mod Collect;

pub mod Contract;

pub mod Domain;

pub mod Emit;

pub mod Model;

pub mod Owner;

pub mod Render;

pub mod Splice;

#[cfg(test)]
mod Tests;
