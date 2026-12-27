//! # Watch: the Rest live provider for `pnpm tauri dev`
//!
//! ## Contract
//!
//! - `Run::Fn(Port, Variant) -> Type<()>`: the `Maintain Watch` verb; resolves
//!   the live-reload port and the Sky shell variant, publishes the Tauri-dev
//!   environment (`LiveReloadPort`, `TauriDev`, `Variant`, and
//!   `node_modules/.bin` first on `PATH`), then runs Rest's existing live watch
//!   pipeline (`Rest::CLI::Run::Fn::Fn` with `Watch --Live`) in-process over
//!   the whole Land workspace until the process stops.
//! - `Port::Fn` / `Variant::Fn`: the explicit flag, then the environment
//!   variable, then the `8129` / `Mountain` defaults the removed
//!   `Script/Watch.mjs` used.
//! - `Environment::Fn` / `Apply::Fn`: the pure environment plan and its
//!   single-threaded publication before the runtime starts.
//! - `Verb::Fn`: the Rest `Watch --Live --Port <p> --Variant <v>` verb, parsed
//!   by Rest's own parser so compiler defaults and flag spellings stay owned by
//!   Rest.
//! - `MUST` reuse Rest's existing live watch pipeline: no watcher loop, owner
//!   classifier, reload server or build orchestration lives here.
//!
//! ## Limits
//!
//! - Runs the Rest watcher linked into Maintain: a Rest source rebuild
//!   refreshes the Rest binary, and the watcher must be restarted through
//!   `cargo run -p Maintain -- Watch` (which rebuilds Maintain) to pick up new
//!   watcher code.
//! - Does not locate or build a separate Rest binary; the live pipeline is
//!   linked in through Maintain's `Rest` library dependency.
//!
//! Because: the removed `Script/Watch.mjs` was only a launcher for
//! `Rest Watch --Live`; the launcher belongs to Rust like every other
//! `package.json` tooling entry, and Rest's own pipeline already owns the
//! watcher.

pub mod Apply;

pub mod Environment;

pub mod Port;

pub mod Run;

pub mod Variant;

pub mod Verb;

#[cfg(test)]
mod Tests;
