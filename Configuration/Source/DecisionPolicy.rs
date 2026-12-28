//! # DecisionPolicy: the one generated decision table of Land
//!
//! ## Contract
//!
//! - `Model` declares the typed `Decision { Kind, Key, Value, Reason,
//!   Provenance, Classified }` row, `Output`, `Summary` and `Finding`, plus the
//!   artifact paths and the `Land.DecisionPolicy/1` schema tag.
//! - `Policy` is the only authored overlay: stock-renderer channels, explicit
//!   transitional `Split` methods and operation-class timeout/retry rows. Every
//!   other decision is derived from the Rest protocol facts
//!   (`vscode-protocol.json`, `channels.json`) and the generated FeatureCore
//!   projection (features, capabilities, per-profile capabilities).
//! - `Derive` implements `Hosted::Derivation::Domain`
//!   (`Maintain.DecisionPolicy`, `decision-policy/1`) and `Validate_Fn`, whose
//!   strict mode rejects unclassified RPC methods, duplicate keys, empty
//!   provenance and summary drift.
//! - `Render` emits
//!   `.config/land/generated/decision-policy/DecisionPolicy.json`,
//!   `Element/Sky/Source/Generated/DecisionPolicy/DecisionPolicy.ts` and
//!   `Element/Mountain/Configuration/Generated/DecisionPolicy/DecisionPolicy.
//!   rs`.
//!
//! ## Limits
//!
//! - Registered in `Derivation::Catalog` as a `CheckedIn` domain (see the
//!   `decision-centralization` report for the exact catalog, ledger and test
//!   pin rows). `Machine::Emit::<Derive::Domain>` is the only write path;
//!   regenerate with `cargo run -q -p Maintain -- DecisionPolicy`, never by
//!   hand. Consumers must delete their hand-maintained ownership booleans,
//!   timeout literals and duplicate feature/capability tables once migrated.

pub mod Derive;

pub mod Gate;

pub mod Model;

pub mod Policy;

pub mod Render;

#[cfg(test)]
mod Tests;
