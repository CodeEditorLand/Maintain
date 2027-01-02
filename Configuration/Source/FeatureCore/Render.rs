//! # FeatureCore::Render: deterministic Rust and TypeScript projections
//!
//! ## Contract
//!
//! - `Render_Rust`: the generated runtime table
//!   (`Element/Mountain/Configuration/Generated/FeatureCore/Manifest.rs`):
//!   `SCHEMA`, `SnapshotFeature`, `FeatureDef`, `CapabilityDef`,
//!   `ProfileSnapshot`, `PROFILES`, `FEATURES`, `CAPABILITIES`, `Compiled`,
//!   `Profile`, `Current` plus the typed `Runtime` module (compile-time feature
//!   constants and capability queries for profile/kind/flavor/build).
//!   `FEATURES` carries every registry row once, including the shared
//!   implementation and availability of the feature's active path; `PROFILES[]`
//!   carries only compact `Enabled`/`Inactive` indices into `FEATURES` (with a
//!   generation-time round-trip check), and the emitted `Features(Profile)` /
//!   `Defines(Profile)` resolvers expand them without duplicating per-profile
//!   rows or build-time defines. The Rust tables are packed into one private
//!   `STRINGS` pool with `u16` columns, deduped shared slice tables for
//!   profiles/flavors, capability values, capability pairs, enabled/inactive
//!   index lists and Cargo feature lists, and const builders that reconstruct
//!   the public `FEATURES`/`CAPABILITIES`/`PROFILES` slices; sorted index
//!   tables back binary-search `Profile`/`Feature`/`Capability` lookups.
//! - `Render_Capability_TS`: the compact Common TypeScript capability/tier
//!   vocabulary
//!   (`Element/Common/TypeScript/Generated/FeatureCore/Capability.ts`):
//!   capability names, domains, defaults, allowed values and pure capability
//!   queries, consumed directly by constant-only consumers such as Wind's Tauri
//!   main-process tier modules.
//! - `Render_Runtime_TS`: the one Common TypeScript runtime capability API
//!   (`Element/Common/TypeScript/Generated/FeatureCore/Runtime.ts`), consumed
//!   through `@codeeditorland/common/Generated/FeatureCore/Runtime.js`; it
//!   re-exports `Capability.ts` so existing imports keep working without
//!   duplicating the capability vocabulary. The exported profile maps derive
//!   from one compact `ProfileRows` table backed by shared string, kind, Cargo
//!   feature, capability and feature-set tables by index, so each profile name
//!   and shared value is emitted once.
//! - `Render_TS`: the Sky defines compatibility projection
//!   (`Element/Sky/Source/Generated/FeatureCore/Defines.ts`), a re-export of
//!   the Common runtime capability API (no second per-profile table).
//! - `Stamp` / `Certificate_JSON`: canonical `Land.Certificate/1` provenance
//!   (generator, regen, policy, input digests, output digests, invariants, gaps
//!   as findings, metadata) so the engine certificate and the committed
//!   artifact are one document.
//!
//! ## Limits
//!
//! - Text only; writes nothing. The engine writes artifacts.
//!
//! ## Hierarchy
//!
//! - `Render_Rust`, `Render_Capability_TS`, `Render_Runtime_TS`, `Render_TS`,
//!   `Digest_Of`, `Stamp`, `Certificate_JSON`, `Is_Reactor_Policy`: public
//!   projection leaves (`<Name>::Fn`).
//! - `Compact_Profile`: FeatureCore-visible leaf (`pub(crate) fn Fn`).
//! - `String_Pool`: the shared string pool struct with its three methods.
//! - Helper leaves (`pub(super) fn Fn`): `R`, `Selectors`,
//!   `Implementation_Expression`, `Unique_Strings`, `Unique_Bytes`,
//!   `Unique_Pairs`, `Column`, `String_Lists`, `Byte_Lists`, `Pair_Lists`,
//!   `Runtime_Fields`, `Registry_Row`, `Ident`, `Unique_Sorted`, `Quoted`,
//!   `Runtime_Rust`, `Intern_String`, `Feature_Index_Of`.

pub mod Digest_Of;

pub mod R;

pub mod Selectors;

pub mod Implementation_Expression;

pub mod String_Pool;

pub mod Unique_Strings;

pub mod Unique_Bytes;

pub mod Unique_Pairs;

pub mod Column;

pub mod String_Lists;

pub mod Byte_Lists;

pub mod Pair_Lists;

pub mod Runtime_Fields;

pub mod Compact_Profile;

pub mod Render_Rust;

pub mod Registry_Row;

pub mod Ident;

pub mod Unique_Sorted;

pub mod Quoted;

pub mod Runtime_Rust;

pub mod Render_Capability_TS;

pub mod Intern_String;

pub mod Feature_Index_Of;

pub mod Render_Runtime_TS;

pub mod Render_TS;

pub mod Stamp;

pub mod Certificate_JSON;

pub mod Is_Reactor_Policy;

