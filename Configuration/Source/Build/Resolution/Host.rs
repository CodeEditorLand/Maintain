//! # Build::Resolution::Host: the host adapter, frontend and resource map one Tauri build reads
//!
//! ## Contract
//!
//! - `Resolve(Environment, WorkbenchRoute) -> Type<Resolution>`: selects the
//!   host adapter through the typed `KnowledgeDCE::Decide::ResolveHostOf`
//!   machine (`Host_And_Embedded`; `Tauri-Server` when `Product=Server` or the
//!   `Remote` preset (the URL-loading `RemoteWeb` route), else `Tauri` when
//!   `TierSchemeAssets=FileSystem` without the `Embedded`/`Minimal` preset,
//!   `Tauri-Embed` otherwise), reads the host row and its `Disk` `Host_Entry`
//!   rows from the compiled-in `Store::Interface::Host` /
//!   `Store::Interface::Host::Declaration::Entry` defaults, filters a named
//!   variant's `Favicon`/`Isolation`/`Manifest.json` entries, rewrites
//!   `MountainRoute/` to `{WorkbenchRoute}/`, and returns the host id, the
//!   embedded-scheme flag, the `frontendDist` value and the resource map (key
//!   relative to `Element/Mountain`, destination). Both Tauri hosts (`Tauri`,
//!   `Tauri-Embed`) resolve `frontendDist` to the embedded `../Sky/Target`
//!   directory because the localhost plugin serves only Tauri's embedded asset
//!   map; only `Tauri-Server` resolves to a URL.
//! - `MUST` be the one resolver:
//!   `Build::Driver::CLI::Stage::TauriConfigOverride::Fn` (the `--config`
//!   override) and `Build::Transaction::Mountain::Tauri::Configure_Tauri::Fn`
//!   (the `tauri.conf.json` rewrite) both consume it, so the two cannot
//!   disagree.
//! - `Tauri_Environment::Fn(LandRoot, Environment)`: the one merge of the four
//!   host keys (`TierSchemeAssets`, `Variant`, `Product`, `LandPreset`) from
//!   the caller environment and the resolved product environment; the Tauri
//!   configuration override, the package source and the verification manifest
//!   all hand `Resolve` this same map.
//! - `Server_Entry() -> String`: the `To` of the `Tauri-Server` row that places
//!   `serve.js` - the bundled server entry path the runtime launcher probes.
//!
//! ## Limits
//!
//! - Reads the compiled-in defaults only; it does not open a store file.
//! - Does not write `tauri.conf.json` or copy resources.

pub mod Resolution;

pub mod Resource_Key;

pub mod Workbench_Route;

pub mod Resolve;

pub mod Tauri_Environment;

pub mod Server_Entry;

pub mod Needed;
