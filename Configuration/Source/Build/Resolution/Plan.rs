//! # Build::Resolution::Plan: the one canonical build plan and resolver
//!
//! ## Contract
//!
//! - `Resolve(LandRoot, Name, Overrides, Supplied, Configuration) ->
//!   Type<Context>`: the sole resolver for `Maintain Build`, `Run`,
//!   `ShowProfile`, `ValidateProfile`, `Resolve`, `Plan`, `--DryRun` and
//!   packaging. It follows a profile alias, resolves the `-reactor` variation
//!   of a route profile, and resolves a configured profile that has no
//!   generated descriptor from the same tables. A generated profile is resolved
//!   from the three generated artifacts:
//!   `.config/land/generated/profiles/<Name>.toml` (the route environment the
//!   cargo alias passes), `Profile_Descriptors.rs` (the route/feature
//!   descriptor) and the typed `FeatureCore::Resolve::All` snapshots (the
//!   expanded FeatureCore dependency closure, capabilities and defines). No
//!   generated JSON snapshot is read. The canonical feature list is composed by
//!   `Cargo_Features::From_Descriptor`, the same composer `Maintain Build`
//!   publishes.
//! - `Context`: the plan plus the resolved profile entry, Route row, Decision
//!   row, canonical environment and server-shell classification. Every CLI
//!   consumer reads these fields instead of resolving the route, features,
//!   icon, Air features, bundle row or output paths again.
//! - `Publish(&Context, &mut Environment)`: publish the resolved Route row,
//!   Decision row, Cargo features, icon key and Air features into one build
//!   environment.
//! - `Fn(LandRoot, Name, Overrides) -> Type<Struct>` /
//!   `With_Configuration(...)`: the plan-only projections for scripts,
//!   `Maintain Build Plan` and the package emitter.
//! - `JSON(&Struct) -> Result<String, String>`: render the plan as one
//!   pretty-printed JSON object with the keys `schema`, `profile`, `base`,
//!   `reactor`, `features`, `airFeatures`, `route`, `landRoute`, `variant`,
//!   `bundleVariant`, `flavor`, `icon`, `outDir`, `staging`,
//!   `requiresDebugRepl`, `bundleMode`, `commands`, `cargoProfile`, `release`,
//!   `shell`, `preset`, `packagePath`, `buildId` and `toolchain`.
//! - `MUST` refuse when the generated TOML, the descriptor and the FeatureCore
//!   snapshot disagree, when a required gate is missing from the FeatureCore
//!   closure, or when an explicit `--Env` override or ambient process
//!   environment variable conflicts with the canonical plan.
//! - `MUST NOT` write files or run a build; it only reads generated data and
//!   the route table. Scripts and launchers consume this one plan instead of
//!   re-specifying profiles, feature lists, output paths or routes.
//!
//! ## Limits
//!
//! - A configured profile without a generated descriptor is resolved from its
//!   configured entry, the Route record and the shared feature composer; its
//!   compiler profile follows the resolved `Release` flag because it has no
//!   generated pairing row.
//! - `outDir` is the compiled artifact directory (`Target/<debug|release>` for
//!   desktop shells, `Element/Rest/Target/Microsoft/VSCode` for Rest-kind
//!   Browser/Node shells). `staging` is the package staging path relative to
//!   the package root (`<Preset>/<IconLabel>/<Profile>`), matching the matrix
//!   package layout.
//!
//! ## Hierarchy
//!
//! - Const leaves: Schema_ID, Critical_Keys (private, pub(super)).
//! - Type leaves: ResolutionPlanRow, Context (struct + Publish impl).
//! - Function leaves one per former function: public Fn, With_Configuration, Resolve, JSON; private Resolve_Generated, Resolve_Custom, Workspace_Configuration, Entry_For, Canonical_Environment, Publish_Resolved, Supplied_Value<'a>, Normalize.
//! - `Tests` holds the former inline test module (10 tests).

pub mod Schema_ID;

pub mod ResolutionPlanRow;

pub mod Context;

pub mod Fn;

pub mod With_Configuration;

pub mod Resolve;

pub mod Resolve_Generated;

pub mod Resolve_Custom;

pub mod Workspace_Configuration;

pub mod Entry_For;

pub mod Canonical_Environment;

pub mod Publish_Resolved;

pub mod Supplied_Value;

pub mod JSON;

pub mod Normalize;

pub mod Critical_Keys;

#[cfg(test)]
mod Tests;
