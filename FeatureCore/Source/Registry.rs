//! # FeatureCore::Registry: the one canonical feature and capability registry
//!
//! ## Contract
//!
//! - `Feature::Features::Fn()`: every declared feature of every build/flavor crate
//!   (`Mountain`, `Rest`, `Maintain`, `Air`), each declared once with its
//!   stable ID, owner, domain, strategy (default `UpstreamTypeScriptShim`),
//!   requirements, non-reactor and reactor implementations, availability
//!   constraints, policy, test hooks, provenance and summary.
//! - `Capability::Capabilities::Fn()`: every tier capability and its allowed values, once.
//! - `Tier::Feature_Rows::Fn()` / `Tier::Feature_Of::Fn`: the tier/flag to Cargo feature
//!   mapping (`TierWebSocket=Mist` -> `MistWebSocket`, truthy `MistDNS` ->
//!   `MistDNS`), derived only from this registry.
//! - `Reactor::Umbrella_Members::Const` / `Reactor::Not_Umbrella::Const`: the canonical
//!   `ReactorBackend` membership; `Reactor::Not_Umbrella::Const` names the slices that
//!   are declared and gate code but are intentionally not umbrella members yet.
//! - `Reactor::Umbrella_Forward::Const`: build-dependency features the `ReactorBackend`
//!   umbrella forwards as `<Dependency>/<Feature>` entries in the Mountain
//!   `[features]` table; `Profile_Descriptor::Invariants` checks the authored
//!   manifest against it.
//! - `Manifest::Read::Fn(Root)`: the owning Cargo `[features]` tables, used only to
//!   prove the authored manifests agree with this registry (the registry is the
//!   canonical owner; manifests stay authored until parity is verified).
//! - Runtime classification: the four `debug-electron*` profiles are
//!   Tauri-built Mountain packages using legacy Electron-compat shims
//!   (`Shell="Electron"`, `Workbench="Desktop"`, `Transport="ElectronIPC"`).
//!   Wind installs Electron globals over Tauri, Rest polyfills
//!   `ipcRenderer`/`process`, and Sky's Electron layout uses Tauri events; no
//!   profile runs Electron. Implementation descriptions below name the
//!   Tauri/Wind host boundary rather than an Electron runtime.
//!
//! ## Limits
//!
//! - Holds declarations and pure lookups only; `Resolve` owns profile
//!   resolution, `Validate` owns invariant decisions and `Render` owns text.
//! - A feature ID is the Cargo feature name for Cargo features. Capability
//!   names are the tier names without the `Tier` prefix; their stable ID is
//!   `Tier.<Name>`.
//!
//! ## Hierarchy
//!
//! One category per semantic family; leaves are nameless (`Struct`, `Fn`, `Const`,
//! `Type`, `Kind`) and reached through path-qualified names:
//!
//! - `Capability`: `Table::Const` (`CAPABILITIES`), `Capabilities::Fn`, `Find::Fn`.
//! - `Feature`: `Table::List::Const` (`FEATURES`), `Features::Fn`, `Find::Fn`, `Find_Of::Fn`.
//! - `Manifest`: `Owners::Const` (`Owner_Manifests`), `Read::Fn`.
//! - `Reactor`: `Umbrella_Members::Const`, `Not_Umbrella::Const`, `Umbrella_Forward::Const`.
//! - `Report`: `Order::Const` (`REPORT_ORDER`).
//! - `Tier`: `Table::Const` (`TIER_FEATURES`), `Feature_Rows::Fn`, `Feature_Of::Fn`,
//!   and `TierFeatureRow::{Struct, Kind, Type, Validate::Fn, As_Container}`.
//!
//! Schema index: this file declares its children and holds no definition of its own.

pub mod Capability;

pub mod Feature;

pub mod Manifest;

pub mod Reactor;

pub mod Report;

pub mod Tier;
