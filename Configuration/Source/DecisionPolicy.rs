//! # DecisionPolicy: the non-duplicated generated decisions of Land
//!
//! ## Contract
//!
//! - `Model` declares the typed `Decision { Kind, Key, Value, Reason,
//!   Provenance }` row, the `BTreeMap`-keyed `Output`, `Summary` and `Finding`,
//!   plus the artifact paths and the `Land.DecisionPolicy/1` schema tag.
//! - `Policy` projects only the non-inferable operation-class timeout/retry
//!   decisions: the 23 authored rows live once in
//!   `Hosted::Backoff::Policy::Operation_Classes` (the single shared Rust const
//!   table also backing `Hosted::Backoff::Policy::Class_Ceilings`) and are
//!   re-exported here as DecisionPolicy's only decision family. Feature
//!   strategies, capability defaults and per-profile capability tiers are owned
//!   by the existing `Maintain.FeatureCore` projections
//!   (`Element/Sky/Source/Generated/FeatureCore/Defines.ts`,
//!   `Element/Mountain/Configuration/Generated/FeatureCore/Manifest.rs`); they
//!   are never re-emitted here.
//! - RPC method ownership is NOT owned here. The single ownership artifact is
//!   `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`
//!   (`MainThreadMethodRows`, generated from the typed policy owner
//!   `Element/Maintain/Configuration/Source/Codegen/Generator/
//!   MainThreadProtocol/Policy.rs` by `Maintain
//!   Codegen/Generator/MainThreadProtocol.rs`). Consumers of ownership read
//!   that artifact; do not add an ownership table here.
//! - `Derive` implements `Hosted::Derivation::Domain`
//!   (`Maintain.DecisionPolicy`, `decision-policy/3`) and `Validate_Fn`, which
//!   rejects empty provenance, map-key drift and summary drift.
//! - `Render` emits only typed projections:
//!   `Element/Common/TypeScript/Generated/DecisionPolicy/DecisionPolicy.ts` and
//!   `Element/Mountain/Configuration/Generated/DecisionPolicy/DecisionPolicy.
//!   rs`; `Rows` projects the same decisions to typed
//!   `Store::Derived::Kind::Enum::DecisionPolicy` rows and publishes them to
//!   `Target/Knowledge.redb` at the catalog emit boundary. No JSON artifact is
//!   emitted; the in-memory `Output` is a typed `BTreeMap`.
//!
//! ## Limits
//!
//! - Registered in `Derivation::Catalog`; its emit writes the checked-in
//!   projections through `Machine::Emit::<Derive::Domain>` and publishes the
//!   typed rows through `Rows::Publish_To`. Regenerate with `cargo run -q -p
//!   Maintain -- DecisionPolicy`, never by hand. Consumers must delete their
//!   hand-written timeout literals once migrated to the generated
//!   operation-class lookup.

pub mod Derive;

pub mod Gate;

pub mod Model;

pub mod Policy;

pub mod Render;

pub mod Rows;

#[cfg(test)]
mod Tests;
