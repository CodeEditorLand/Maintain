//! # Codegen::Sync::Run: the one entry point for the nine Sync artefacts
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render every artefact
//!   from its derived facts, hand each one to `Generator::Codegen::Engine::Emit::Write`
//!   (which compares and writes unless `DryRun`), print one line per output file
//!   and the channel warnings, and return whether any output changed. The
//!   channel mirror artefact owns three output files (`Channel.ts`,
//!   `Channel.Constants.ts` and `Channel.Table.ts`) printed under the one
//!   `sync-channel-mirror` class.
//! - `MUST` render every artefact before the first write, so a failure in one
//!   generator leaves the tree untouched (mechanism: all `Plan` calls precede
//!   `Emit::Write`).
//! - `MUST` keep the printed class order `sync-handlers`, `sync-channels`,
//!   `sync-sky-events`, `sync-channel-mirror`, `sync-channel-event`,
//!   `sync-channel-route`, `sync-defines`, `sync-channel-stub`,
//!   `sync-discard-vocabulary` (mechanism: the `Show::Fn` order).
//! - `MUST` print the channel warnings after the artefact lines (mechanism:
//!   `SkyChannel::Warn` after the `Show::Fn` calls).
//! - `MUST NOT` write when `DryRun` is true (mechanism: `Emit::Write` receives
//!   `DryRun` and compares without writing).
//!
//! ## Limits
//!
//! - Does not choose or validate a destination path; each artefact child owns
//!   the path it returns.
//! - Does not verify the generated TypeScript compiles itself; the shared
//!   `Emit::Write` write stage gates each changed `.ts` output once at its real
//!   path.
//!
//! Because: one orchestrator owns the dry-run and write decision and the
//! producer stamp, so every artefact is compared and written the same way.
//!
//! Schema index: `Run` declares its children and owns no definition of its
//! own.

mod Constants;

pub mod Fn;
