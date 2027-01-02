//! # ContributionGraph: VS Code's contribution graph and product DCE liveness plan
//!
//! ## Contract
//!
//! - `Model` and `Facts` live in the lower `ContributionGraph` leaf crate
//!   (`::ContributionGraph::{Model, Facts}`); this module keeps the graph
//!   computation (`Compute`), `Liveness` and the `DCE` liveness plan Rest
//!   consumes for build-time DCE.
//! - `Compute`: pure join/reachability/orphan computation over the typed
//!   store-backed contribution facts (`commands`, `menus`, `keybindings`,
//!   `extensionpoints`, `contributions`) read from `Target/Knowledge.redb`.
//! - `Liveness`: evaluates contribution gates over the compiled profile
//!   descriptors (`Build::Resolution::Profile_Descriptor::All`) so every
//!   profile and its Cargo features share one gate table.
//! - `DCE`: the derived liveness plan Rest compiles in as the generated
//!   `Element/Rest/Configuration/Generated/ContributionLiveness.rs` table; the
//!   graph-provable keep rules (`required-entry`,
//!   `imported-by-workbench-module`, `reachable`, `no-fact-reference`,
//!   `extension-contributed`) classify every High workbench-module prune
//!   candidate, and Rest's opt-in `Disable::Liveness` guard decides over the
//!   compiled module graph.
//! - Ownership: GeneratorRegistry row `Maintain.ContributionGraph`
//!   (`Producer = "Maintain ContributionGraph"`, `Gate = "derivations"`, `Regen
//!   = "cargo run -q -p Maintain -- ContributionGraph Emit"`) owns the generated
//!   table; it is a bounded compile-time projection (packed string pool and
//!   positional columns, High candidates only) consumed by Rest's build-time
//!   guard. No `Store::Derived` kind or runtime redb reader exists for the
//!   plan, so it stays generated rather than mirrored; never hand-edit it.
//!
//! ## Limits
//!
//! - The graph is static: runtime `executeCommand` calls and dynamic
//!   `setContext` writes are not consumer edges, so orphans are review
//!   candidates, never automatic deletions.
//! - `DCE::Emit(Root)` derives the facts and compiled profile descriptors,
//!   validates the typed plan and writes the generated table write-if-changed;
//!   the `Maintain ContributionGraph Emit` CLI verb exposes it.
//! - The plan never deletes or rewrites a module; it only feeds Rest's opt-in
//!   `LAND_CONTRIBUTION_DCE` pass, which blanks a module through `Disable::Fn`
//!   only after the guard proves no compiled module imports or references it.

pub mod Compute;

pub mod DCE;

pub mod Liveness;
