//! # StateAuthority: the one Rust-owned state-authority matrix derivation
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Output, String>` reads the same source facts the
//!   retired `.mjs` pair read: the typed Services manifest owned by
//!   `Maintain::CodegenServices::Services::Record::Manifest::Fn::Fn` (bag keys
//!   and their Rest service facts, read in-process with no JSON copy; its
//!   `SourceDigests` and derivation fingerprint cover both the manifest barrel
//!   and the full `Record/Manifest` row-leaf tree), the
//!   typed `Store::Derived::Kind::Enum::MainThreadProtocol` rows in
//!   `Target/Knowledge.redb`, Sky bridge gates/channels in
//!   `Element/Sky/Source/Function/Sky/Bridge/`, the typed
//!   `Common::IPC::Descriptor::Table::Events()` rows for the descriptor-driven
//!   DOM mirror channels, Wind's `SkyEvent.ts` and the authored
//!   `Element/Maintain/Configuration/Codegen/SkyBridgeAdaptersPolicy.json`
//!   channel rows.
//! - `Output` is the typed `Land.StateAuthority/1` matrix: seven domain rows,
//!   summary counts, per-source SHA-256 digests, generator provenance and a
//!   canonical digest. `TypeScript(Output)` emits the typed projection
//!   `Element/Common/TypeScript/Generated/StateAuthority/StateAuthority.ts`
//!   (`export const StateAuthorityMatrix = {...} as const`), consumed through
//!   `@codeeditorland/common/Generated/StateAuthority/StateAuthority.js`; no
//!   internal JSON artifact is emitted.
//! - `Domain` implements `Hosted::Derivation::Domain`
//!   (`Maintain.StateAuthority`, `state-authority/1`); `Check(Root)` is the
//!   read-only drift gate that derives fresh bytes and rejects a stale or
//!   missing StateAuthority.ts projection.
//! - `Rows(Output)` maps each domain to one typed `Derived::StateAuthority`
//!   redb row (Authority, UpstreamServices, Projections, Channels, DomMirrors,
//!   RemovedSymbols, Mirrors, InstallSites, per-status counts and
//!   SourceDigests). `Publish(Root)` derives and publishes them through
//!   `Store::Derived::Publish::Fn` to `Target/Knowledge.redb`;
//!   `Publish_To(StorePath, Output)` takes an explicit store path.
//! - `Publish` is the `Maintain.StateAuthority` stage: the key is the
//!   derivation input key, the generator version and the section configuration;
//!   a current `Target/Knowledge.redb#DerivedStateAuthority` section hits with
//!   `Ok(0)`. On a write-path miss the recorded section object is verified and
//!   restored through `Provenance::Digest::Section::Restore_Stage::Fn` (decode,
//!   replace the typed kind, re-read and re-verify the section digest) before
//!   the body runs; a miss derives and publishes, then records the section
//!   bytes through `Record_With`. Missing or corrupt objects, stale keys and a
//!   disabled cache always miss and re-derive.
//! - Generator: `cargo run -q -p Maintain -- StateAuthority`; gate: `cargo run
//!   -q -p Maintain -- StateAuthority --Check`.
//!
//! ## Limits
//!
//! - Static source inspection only; it never runs the workbench, Mountain or
//!   Cocoon. Report-only rows name duplicated caches/registries whose authority
//!   split is not yet settled by a single source fact.
//! - `Machine::Emit::<Domain>` is the only write path; `Fn` and `Check` never
//!   write artifacts.
//!
//! ## Hierarchy
//!
//! - `Constant`: identity tags (`Constant::Identity`), the input list
//!   (`Constant::Inputs::Const`) and crate-relative source paths
//!   (`Constant::Source`).
//! - `Model`: the typed matrix rows (`Fact`, `Entry`, `Report`) and `Input`.
//! - `Support`: private source, policy, registration, event, service, protocol,
//!   gate and fact helpers.
//! - `Derive`: the matrix derivation (`Derive::Fn`).
//! - `Render`: the TypeScript projection (`Render::TypeScript::Fn`) and artifact
//!   builder (`Render::Artifacts::Fn`).
//! - `Derived`: typed redb rows (`Derived::Rows::Fn`), explicit-path publish
//!   (`Derived::Publish_To::Fn`) and stage publish (`Derived::Publish::Fn`).
//! - `Domain`: the `Hosted::Derivation::Domain` type (`Domain::Struct::Struct`)
//!   with `ID`, `VERSION` and `Derivation`.
//! - `Gate`: the read-only drift gate (`Gate::Check::Fn`).
//! - `Test`: the unit tests and scratch helpers.
//!
//! Schema index: this file declares its children and owns no definition of its
//! own.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "Library/Constant.rs"]
pub mod Constant;

#[path = "Library/Derive.rs"]
pub mod Derive;

#[path = "Library/Derived.rs"]
pub mod Derived;

#[path = "Library/Domain.rs"]
pub mod Domain;

#[path = "Library/Gate.rs"]
pub mod Gate;

#[path = "Library/Model.rs"]
pub mod Model;

#[path = "Library/Render.rs"]
pub mod Render;

#[path = "Library/Support.rs"]
pub(crate) mod Support;

#[cfg(test)]
#[path = "Library/Test.rs"]
mod Test;
