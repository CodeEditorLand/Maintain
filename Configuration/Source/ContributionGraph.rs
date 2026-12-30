//! # ContributionGraph: VS Code's contribution graph, liveness and projections
//!
//! ## Contract
//!
//! - `Model`: the typed graph (commands, menus, keybindings, configuration
//!   keys, views/containers, context keys, API proposals, activation events,
//!   extension dependencies, languages/grammars/themes, workbench modules,
//!   edges, orphans, prune candidates, per-profile liveness and gates).
//! - `Facts`: reads the canonical store-backed Rest fact tables (`commands`,
//!   `menus`, `keybindings`, `extensionpoints`, `contributions`) from
//!   `Target/Knowledge.redb` through `Generator::Fact::Read::Fn` with the typed
//!   `Store` readers, never by re-scanning upstream source.
//! - `Liveness`: evaluates contribution gates over the compiled profile
//!   descriptors (`Build::Resolution::Profile_Descriptor::All`) so every
//!   profile and its Cargo features share one gate table.
//! - `Compute`: pure join/reachability/orphan computation over the typed rows.
//! - `Render`: deterministic Rust and TypeScript typed projections, the compact
//!   per-profile liveness TypeScript projection, the Rest liveness table, the
//!   provenance certificate and typed `Derived::ContributionGraphReport` rows.
//! - `DCE`: the derived liveness plan Rest compiles in as the generated
//!   `Element/Rest/Configuration/Generated/ContributionLiveness.rs` table; the
//!   graph-provable keep rules (`required-entry`,
//!   `imported-by-workbench-module`, `reachable`, `no-fact-reference`,
//!   `extension-contributed`) classify every High workbench-module prune
//!   candidate, and Rest's opt-in `Disable::Liveness` guard decides over the
//!   compiled module graph.
//! - `Derive::Domain`: the `Hosted::Derivation::Domain` adapter
//!   (`Maintain.ContributionGraph`, version `contribution-graph/1`), callable
//!   through `Hosted::Derivation::Machine::{Derive,Emit}`.
//! - `Gate`: freshness and invariant check consumed by `Maintain Gate`.
//!
//! ## Limits
//!
//! - The graph is static: runtime `executeCommand` calls and dynamic
//!   `setContext` writes are not consumer edges, so orphans are review
//!   candidates, never automatic deletions.
//! - Source configuration keys, views, view containers and context keys come
//!   from the Rest contribution fact, which resolves literals and same-file
//!   constants only; computed identifiers are holes.
//!
//! `Model` and `Facts` live in the lower `ContributionGraph` leaf crate
//! (`::ContributionGraph::{Model, Facts}`); this module keeps the graph
//! computation (`Compute`), `Liveness`, `DCE`, the domain adapters (`Derive`,
//! `Gate`, `Render`), `Generated` and `Tests`.
//!
//! Because: contribution liveness was previously spread across hand tables and
//! runtime lookups; one derived graph feeds typed projections, gates and the
//! shared derivation machine.

pub mod Compute;

pub mod DCE;

pub mod Derive;

pub mod Gate;

pub mod Generated;

pub mod Liveness;

pub mod Render;

#[cfg(test)]
mod Tests;
