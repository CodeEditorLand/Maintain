//! # CodegenIdentity::Identity::BuildInfo: collect and emit the typed build info projections
//!
//! ## Contract
//!
//! - `Collect::Fn`: resolve one `Identity::BuildInfo::Struct` from the decoded
//!   product identity and the resolved `.env.Land*` environment; build date,
//!   build kind, platform and feature set come from the optional
//!   `LandBuildDate`/`BuildDate`/`SOURCE_DATE_EPOCH`,
//!   `LandBuildKind`/`BuildKind`, `LandBuildPlatform`/`BuildPlatform` and
//!   `LandBuildFeatures` variables, and default to `unknown`, `product`, the
//!   host `<os>-<arch>` and an empty set.
//! - `Emit::Fn`: write the Rust, TypeScript and Markdown projections through
//!   `Generator::CodegenEngine::Engine::Emit::Write`, splice the `version` field of
//!   `Element/Mountain/tauri.conf.json` to the same version, and return whether
//!   any output changed.
//! - `MUST` write only when bytes differ and `DryRun` is false (mechanism:
//!   `Generator::CodegenEngine::Engine::Emit::Write` byte comparison and `DryRun` flag).
//! - `MUST` be the single owner of the tracked
//!   `Element/Mountain/tauri.conf.json` `version`: no build script or
//!   `Configure_Tauri` transaction rewrites the file, so Rest's fact snapshot
//!   input digest stays stable across builds.
//! - Refuses an environment resolution, collection or write failure as
//!   `Enum::Refused` / `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not read `product.json` itself; the parent generator passes the
//!   decoded product identity.
//! - Does not run a build: build kind, platform and features are whatever the
//!   resolved environment states for this codegen run.
//!
//! Schema index: `BuildInfo` declares its children and owns no definition of
//! its own.

pub mod Collect;

pub mod Constants;

pub mod Emit;
