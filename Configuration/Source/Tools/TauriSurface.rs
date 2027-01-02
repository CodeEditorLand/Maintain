//! # Tools::TauriSurface: Mountain's Tauri security surface, derived in Rust
//!
//! ## Contract
//!
//! - Sources of truth: the `generate_handler![...]` block in Mountain's
//!   `Binary/Main/Entry/Window/Build.rs` (resolved to `#[tauri::command]`
//!   definitions by Rust function name; the wire name is `rename = "..."` when
//!   present, the Rust fn name otherwise), the capability policy in
//!   `Element/Mountain/Configuration/TauriSecurity.json`, authored webview
//!   sources (`@tauri-apps/api/*` imports, literal `plugin:<name>|<command>`
//!   invocations, `data-tauri-drag-region`), the CSP in `tauri.conf.json` and
//!   the static MIME table in `Hosted::MIME::FromExtension::ROWS`.
//! - Derives `Element/Mountain/permissions/default.toml`,
//!   `Element/Mountain/capabilities/<name>.json` and
//!   `Element/Mountain/Configuration/Generated/Tauri/Security.rs`.
//! - Also derives the additive per-profile projection from the one
//!   feature/capability graph (`FeatureCore::Resolve::All`, whose typed
//!   `FeatureSnapshot.CargoFeatures` already expands default members,
//!   `FeatureCore` route gates, tier-derived features and the Air sidecar
//!   projection through the registry `Requires` closure):
//!   `Element/Mountain/Configuration/Generated/Tauri/SecurityProfiles.rs`
//!   (typed profile-indexed table with deduplicated surfaces; profile rows
//!   derive both identifiers from the profile name through one macro table) and
//!   `Element/Mountain/permissions/profiles/<profile>.toml` (profile-exact app
//!   permission aggregates). The profile-exact capability document stays in
//!   memory on `Profile::Row::ProfileProjection::Struct.CapabilityJSON` for
//!   the opt-in build override (`TauriConfigOverride` derives it fresh through
//!   `Profile::Projection::For::Fn`);
//!   no per-profile JSON or `Manifest.json` file is emitted. The aggregate
//!   `default` artifacts keep their historical bytes; the profile projection
//!   uses `Command::Features::Fn` so gated handlers are granted only by
//!   profiles
//!   that enable their `#[cfg(feature = "...")]` gate.
//! - `Verb::Enum::Enum::Generate { Check }`: write-if-changed (through
//!   `Runtime::Project::Fn`); `--Check` fails when any artefact would change.
//! - `Verb::Enum::Enum::Verify`: read-only validation of freshness, ACL
//!   completeness, capability permission validity/minimality, loopback remote
//!   patterns, CSP
//!   shape and cross-profile agreement, and the MIME table.
//! - `Validation::Check::Fn(Root) -> ValidateModel::Report::Report`: the same
//!   validation in the shared `Maintain Validate` report shape (registered as
//!   `tauri-surface`).
//! - `MUST` parse Rust with `syn` (with a regex fallback when a file does not
//!   parse), JSON with `serde_json` and TOML with `toml` (mechanism: parser
//!   calls below).
//!
//! ## Limits
//!
//! - Does not execute JavaScript or build Tauri; it is a static model.
//! - Gated (`#[cfg(feature = ...)]`) handlers are listed unconditionally: an
//!   allow entry for a command absent from the current build is inert. The
//!   profile projection is the least-privilege view: it lists a gated handler
//!   only for profiles whose resolved feature set enables its gate.
//! - Does not own the shared validation harness; `Validation::Check::Fn` is
//!   called by `Maintain Validate` and its registry lives in `Validate::Registry`.
//!
//! ## Index
//!
//! - Schema index: this file declares its children `Command`, `Constant`,
//!   `Descriptor`, `Manifest`, `Mime`, `Operation`, `Permission`, `Profile`,
//!   `Surface`, `Validation`, `Verb` and `Webview`; each child is a `pub mod`
//!   router and owns its own contract and nameless leaf items (`Fn`,
//!   `Struct`, `Enum`, `Const`, `Type`). `Tests` keeps the existing unit-test
//!   module path.
//!
//! Because: the capability ACL must be derived from the same handler
//! registrations the binary compiles, not hand-maintained in parallel.

pub mod Command;

pub mod Constant;

pub mod Descriptor;

pub mod Manifest;

pub mod Mime;

pub mod Operation;

pub mod Permission;

pub mod Profile;

pub mod Surface;

pub mod Validation;

pub mod Verb;

pub mod Webview;

#[cfg(test)]
mod Tests;
