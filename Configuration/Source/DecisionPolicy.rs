//! # DecisionPolicy: the non-duplicated generated decisions of Land
//!
//! ## Contract
//!
//! - `Model` declares the typed `Decision { Kind, Key, Value, Reason,
//!   Provenance }` row, the `BTreeMap`-keyed `Output`, `Summary` and `Finding`,
//!   plus the artifact paths and the `Land.DecisionPolicy/1` schema tag.
//! - `Policy` holds only non-inferable exceptions: the authored operation
//!   classes (timeout/retry policy). Everything else is derived from the
//!   existing `Maintain.FeatureCore` projection (`FeatureCore.json`): feature
//!   strategies, capability defaults and per-profile capability tiers.
//! - RPC method ownership is NOT owned here. The single ownership artifact is
//!   `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`
//!   (`MainThreadMethodRows`, generated from
//!   `Element/Cocoon/Configuration/Protocol/MainThreadProtocolPolicy.json` by
//!   `Maintain Codegen/Generator/MainThreadProtocol.rs`). Consumers of
//!   ownership read that artifact; do not add an ownership table here.
//! - `Derive` implements `Hosted::Derivation::Domain`
//!   (`Maintain.DecisionPolicy`, `decision-policy/2`) and `Validate_Fn`, which
//!   rejects empty provenance, map-key drift and summary drift.
//! - `Render` emits only typed projections:
//!   `Element/Sky/Source/Generated/DecisionPolicy/DecisionPolicy.ts` and
//!   `Element/Mountain/Configuration/Generated/DecisionPolicy/DecisionPolicy.
//!   rs`. No JSON artifact is emitted; the in-memory `Output` is a typed
//!   `BTreeMap`.
//!
//! ## Limits
//!
//! - Registered in `Derivation::Catalog` as a `CheckedIn` domain by
//!   maintain-codegen-unification. `Machine::Emit::<Derive::Domain>` is the
//!   only write path; regenerate with `cargo run -q -p Maintain --
//!   DecisionPolicy`, never by hand. Consumers must delete their hand-written
//!   timeout literals and duplicate feature/capability tables once migrated.

pub mod Derive;

pub mod Gate;

pub mod Model;

pub mod Policy;

pub mod Render;

#[cfg(test)]
mod Tests;
