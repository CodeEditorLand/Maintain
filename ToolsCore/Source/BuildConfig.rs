//! # ToolsCore::BuildConfig: Land's Cargo and Tauri build configuration invariants
//!
//! ## Contract
//!
//! - `.cargo/config.toml` owns no `[profile.release]` table and no `lto`
//!   setting (Cargo config profile keys would silently override the manifest).
//! - `.cargo/config.toml` bounds `[build] jobs` to an explicit positive worker
//!   count (memory-aware bounded parallelism; never unbounded auto-detection
//!   and never an oversized hardcode), keeps `target-dir = "Target"` and keeps
//!   `[profile.dev.package."*"] incremental = false`.
//! - `.cargo/config.toml` is the one profile owner for the workspace: the root
//!   config declares the hot-crate `[profile.dev.package.<hot>]` tables and no
//!   Element keeps its own `.cargo/config.toml` profile table. Cargo reads
//!   config from the working directory upward, so a per-Element table changed
//!   the opt-level of a shared crate by invocation directory and split the
//!   shared `Target` into duplicate artifacts.
//! - `Store` and `Tabular` declare no optional feature split and no member
//!   enables features on them, so Store, Rest, Maintain, Exchange and Mountain
//!   link one Store/Tabular artifact per profile.
//! - Root `.cargo/config.toml` MUST equal the `TemplateCore` CargoConfig
//!   projection: `Element/Maintain/TemplateCore/Source/CargoConfig/Head.toml`
//!   followed by `Tail.toml`. Drift such as `[build] jobs` or `[env]
//!   MAINTAIN_WORKERS` values is refused statically; regenerate with `cargo run
//!   -q -p Maintain -- Template`.
//! - The command binaries keep their dependency boundaries: `Store`, `Tabular`,
//!   `Exchange` and `Rest` never depend on a higher Element crate, and
//!   `Maintain`'s documented `Rest` edge stays the single upward edge.
//! - Build-script and emitter sources watch only existing semantic inputs:
//!   plain `Watch`/`Watch_Exact` and unguarded raw `cargo:rerun-if-changed`
//!   prints are refused in build scripts/emitters (they must use
//!   `Watch_Existing` or a guarded existing-path helper), `.git/index` is never
//!   watched, and no `Watch_Existing` literal names an over-broad
//!   metadata/documentation/test/generated/platform directory.
//! - `Identity` inventory filters package-root entries to semantic inputs
//!   (`Semantic_Entry`) and snapshots only those entries (`In_Inventory`), so
//!   documentation, tests and generated trees are neither watched nor hashed.
//! - Workspace boundary invariants: member manifests declare no `[profile]` or
//!   `[workspace]` table (the workspace manifest owns profiles and there is one
//!   workspace); Substrate crates never depend on Element crates; no member
//!   depends on the top-level `Maintain` consumer (leaf crates never depend on
//!   their parent); and the normal/build dependency graph is acyclic.
//! - Workspace graph completeness: every discovered crate manifest under
//!   `Element/` and `Substrate/` (honouring `[workspace] exclude` and nested
//!   workspaces) is listed in `[workspace] members` and every member has a
//!   manifest; every member `workspace = true` dependency key resolves in
//!   `[workspace.dependencies]`; every internal `[workspace.dependencies]` path
//!   entry points at a current member and is referenced by at least one member
//!   (no orphan leaf crates, missing keys or stale internal entries).
//! - Semantic cache identity invariants: stage/generator/cache key sources
//!   never put `CARGO_PKG_VERSION`, file modification time (`.modified()`),
//!   file size (`file_size()`/`Meta.len`) or `rerun-if-changed` watches into an
//!   identity, and carry explicit semantic schema/generator tags
//!   (`land.stage-cache-producer/1`, `land.regenerate-checkpoint/1`,
//!   `land-bundle-cache-key/1`, `Stage_Digests`, `Identity_From_Digests`).
//!   `Hosted::Derivation::Incremental` is excluded by design: it is an opt-in
//!   metadata-validated content-digest fast path with `verify`/`off` trust
//!   modes, not a stage/generator key.
//! - Cache layout invariants: every shared cache family resolves its root and
//!   limits through `Hosted::Cache::Layout` (`Kind`, `Directory`/`Resolve`,
//!   `Limits`, `Knob`); no cache owner repeats a family directory literal, a
//!   family environment prefix, `Limits::From_Env` or `Shared::Root` outside
//!   the Layout/Shared owners. Documented exceptions:
//!   `Hosted::Derivation::Incremental` intentionally uses the OS temp root
//!   (`LAND_DERIVER_CACHE_DIR`), the Registry Reactor keeps its legacy
//!   `LAND_REACTOR_REGISTRY_*` knob adapter, and the rustdoc per-Element
//!   `Documentation/Rust/debug/doc-cache` root stays inside its Element's
//!   dedicated rustdoc tree while its limits still resolve through
//!   `Layout::Limits(Kind::Stage)`.
//! - Identity revision and dependency identity are package-scoped:
//!   `Snapshot::Digest` seals `Snapshot.Tree` only (Reference/Commit are
//!   provenance), `Snapshot::Read` builds the semantic package tree, and
//!   `Dependency` seals the package's resolved lockfile closure
//!   (`land.identity.dependency-closure/1`).
//! - `Cargo.toml` `[profile.release]` keeps `lto = false`, `codegen-units = 1`,
//!   `panic = "abort"` and `strip = true`.
//! - Maintain's Tauri `--config` override blanks `build.beforeBuildCommand`,
//!   the Execute stage still runs the one Sky `prepublishOnly --filter=
//!   @codeeditorland/sky --force` build before the Tauri CLI, and the tracked
//!   `tauri.conf.json` still declares a non-empty hook Maintain overrides.
//! - `Check(Root) -> ValidateModel::Report::Report` (registered as
//!   `build-config`).
//!
//! ## Limits
//!
//! - Reads TOML with `toml` and JSON with `serde_json`; writes nothing and
//!   needs no cargo/Node build.
//!
//! Because: these invariants are easy to break silently and expensive to
//! discover in a full matrix rebuild.
//!
//! ## Hierarchy
//!
//! - Public leaves (`pub fn Fn`): `Check` and `Run`.
//! - Authored const leaves (`pub(super) const Const`): `Cargo_Config`,
//!   `Cargo_Config_Head`, `Cargo_Config_Tail`, `Manifest`, `Tauri_Config`,
//!   `Override`, `Execute`, `Excluded_Watch_Components`, `Watch_Emitter_Directories`.
//! - Private helper leaves (`pub(super) fn Fn`): one leaf per former helper.

pub mod Cargo_Config;

pub mod Cargo_Config_Head;

pub mod Cargo_Config_Tail;

pub mod Manifest;

pub mod Tauri_Config;

pub mod Override;

pub mod Execute;

pub mod Check;

pub mod Element_Configs;

pub mod Hot_Packages;

pub mod Member_Manifest;

pub mod Package_Name;

pub mod Dependencies;

pub mod Dependency_Package;

pub mod Mountain_Build_Dependencies;

pub mod Manifest_Dependency_Packages;

pub mod Feature_Split;

pub mod Boundary_Violations;

pub mod Excluded_Watch_Components;

pub mod Watch_Emitter_Directories;

pub mod Collect_Rust_Files;

pub mod Watch_Source_Violations;

pub mod Build_Script_Watch_Violations;

pub mod Identity_Inventory_Guard;

pub mod Dependency_Packages;

pub mod Workspace_Boundary_Violations;

pub mod Code_Text;

pub mod Cache_Source_Violations;

pub mod Cache_Identity_Violations;

pub mod Cache_Layout_Source_Violations;

pub mod Cache_Layout_Violations;

pub mod Identity_Scoped_Guard;

pub mod Workspace_References;

pub mod Walk_Crate_Directories;

pub mod Discovered_Crate_Directories;

pub mod Workspace_Graph_Violations;

pub mod Cargo_Config_Projection_Violations;

pub mod ContainsKey;

pub mod Run;

#[cfg(test)]
mod Tests;
