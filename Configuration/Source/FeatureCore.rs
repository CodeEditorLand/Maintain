//! # FeatureCore: the one unified core of features and capabilities
//!
//! ## Contract
//!
//! - One canonical registry (`::FeatureCore::Registry` in the lower
//!   `FeatureCore` crate) declares every feature and tier capability of every
//!   build/flavor once: stable ID, owner, domain, strategy (default
//!   `UpstreamTypeScriptShim`: upstream VS Code TypeScript compiled through
//!   Rest/Sky/Wind behind a thin shim; Rust-native only at the host boundary,
//!   build/control plane or measured performance paths), requirements,
//!   non-reactor and reactor implementations, host/transport/ tier
//!   availability, default/opt-in policy, conformance/test hooks, provenance
//!   and summary.
//! - `Resolve` maps every generated profile/flavor (all 96: base and
//!   `-reactor`, Tauri/Electron/Browser/Node, Grove/WASM/Worker, Bundled/
//!   Production/Shim, Rest Reactor/non-Reactor) to one `FeatureSnapshot`
//!   carrying the resolved capabilities, defines, enabled features,
//!   availability and conformance hooks. Non-reactor and reactor plans route
//!   through the same core; reactor profiles differ only by the reactor rows
//!   the snapshot enables.
//! - `Graph` projects the canonical rows into the typed feature graph (feature
//!   -> dependencies -> profiles -> capabilities -> gates -> projections) and
//!   publishes it to `LibraryStore::Derived::FeatureGraph`
//!   (`DerivedFeatureGraph` in `Target/Knowledge.redb`); no internal JSON
//!   hand-off is emitted.
//! - `Derive::Domain` (`Maintain.FeatureCore`, version `feature-core/4`) emits
//!   the generated Mountain runtime table (`Generated/FeatureCore/Manifest.rs`,
//!   with one `FeatureDef` row per registry feature, compact per-profile
//!   `Enabled`/`Inactive` indices and the `Features(Profile)` /
//!   `Defines(Profile)` resolvers plus the typed `Runtime` capability API), the
//!   compact Common TypeScript capability/tier vocabulary
//!   (`Element/Common/TypeScript/Generated/FeatureCore/Capability.ts`), the
//!   generated Common TypeScript runtime capability API
//!   (`Element/Common/TypeScript/Generated/FeatureCore/Runtime.ts`, which
//!   re-exports the compact capability module), the Sky defines compatibility
//!   re-export (`Generated/FeatureCore/Defines.ts`) and the canonical
//!   certificate.
//! - `ServicePlan` derives the Rust-eligible service plan from the same
//!   capability rows plus tier defaults (`Hosted::Environment::Registry`),
//!   operation budgets (`DecisionPolicy::Policy`) and ownership facts
//!   (`Ownership::Contract::Owner_Crate`): one typed row per capability mapping
//!   it to its Rust host owner, stock TS/Node owner, external service or
//!   disabled state with rationale and follow-up, emitted as
//!   `Generated/FeatureCore/ServicePlan.rs` and
//!   `Generated/FeatureCore/ServicePlan.ts`.
//! - `ProfileSurfaces` derives the profile-parameterized Surface policy and
//!   variant coverage matrix from the generated profile descriptors, the
//!   resolved `FeatureSnapshot` capability maps, `ServicePlan` value-based
//!   host/owner classification and the canonical `SurfaceDescriptor` Container
//!   rows (through the shared `Surface::Project`/`Surface::Report`/
//!   `Surface::Validate` helpers): every generated profile resolves every
//!   capability to a valid value and keeps every canonical surface row with no
//!   implicit disable and no lost functionality, and every
//!   variant/shell/workbench/preset group is covered. `Derive::Domain` emits
//!   its Rust and TypeScript projections as
//!   `Generated/FeatureCore/ProfileSurfaces.rs` and
//!   `Generated/FeatureCore/ProfileSurfaces.ts` from the same matrix and
//!   includes the matrix invariants in the core invariants.
//! - `Validate` owns the invariants and gaps: unique IDs, resolvable
//!   requirements, implementations, registry/manifest parity, ReactorBackend
//!   umbrella membership, upstream-shim default, 96-profile coverage,
//!   non-reactor/reactor parity, capabilities, tier features and conformance
//!   hooks.
//!
//! ## Limits
//!
//! - The registry owns declarations; the existing profile resolver
//!   (`Template::Profiles::Resolve`) and Cargo manifests stay the build's
//!   execution path and are checked for parity here. The compatibility adapters
//!   `::CodegenTier::Output::Tier::Table::Capabilities` and
//!   `::CodegenTier::Output::Tier::CargoFeatures` delegate to this core;
//!   per-flavor forks are deleted only after parity tests pass.
//! - `Maintain.FeatureCore` is a `CheckedIn` derivation: regenerate with `cargo
//!   run -q -p Maintain -- FeatureCore`; never hand-edit its outputs. Any
//!   renderer or template change invalidates the committed certificate, so the
//!   same regeneration must refresh the output digests/bytes (Runtime.ts,
//!   Capability.ts, Manifest.rs, Defines.ts) before `FeatureCoreCheck`.

pub mod Contract;

pub mod Derive;

pub mod Graph;

pub mod Render;

pub mod ProfileSurfaces;

pub mod Resolve;

pub mod RoutePolicy;

pub mod ServicePlan;

pub mod Validate;

#[cfg(test)]
mod Tests;
