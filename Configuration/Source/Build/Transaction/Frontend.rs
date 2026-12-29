//! # Build::Transaction::Frontend: content-addressed skip cache for the frontend stage
//!
//! ## Contract
//!
//! - `Run::Fn(Root, Env, Generator, Full, Materialize)`: with
//!   `LAND_REACTOR_BUILD=1`, computes a content fingerprint over the frontend
//!   stage inputs (`Fingerprint`), and when the recorded marker for that
//!   fingerprint still matches the output tree (`Outputs`) and the Sky pages
//!   (`Sky_Digest`), skips `Full` (the `pnpm ... prepublishOnly --filter=
//!   @codeeditorland/sky` Sky pages build plus `Prepare_Frontend`). When the
//!   fingerprint matches and the Sky pages still match the marker but the
//!   materialized frontend is missing or altered, runs only `Materialize`
//!   (`Prepare_Frontend`) and refreshes the marker. Otherwise runs `Full`
//!   unchanged and records the marker on success.
//! - `MUST` leave the default (env unset) path byte-identical: `Run::Fn` calls
//!   `Full` directly without reading or writing the cache or hashing inputs.
//! - `MUST` never fail a build because cache I/O failed: a missing, malformed
//!   or unwritable marker is a miss and `Full` still runs.
//! - `MUST` return `Full`/`Materialize` errors unchanged and never record a
//!   marker for a failed run.
//! - Cache location: `LAND_REACTOR_FRONTEND_CACHE` when set (absolute or
//!   relative to the workspace root), else
//!   `<Hosted::Cache::Shared::Root>/frontend-cache` (the shared main-checkout
//!   `Target/build-reactor/frontend-cache`, overridden by
//!   `LAND_REACTOR_FRONTEND_CACHE` or `LAND_SHARED_CACHE`); the single typed record
//!   is one `Hosted::Cache::Manager` entry (namespace `maintain-frontend`, slot
//!   `frontend`, producer `FORMAT`, source the input fingerprint) under the
//!   manager's `entries/` layout. A changed input fingerprint reads as stale (a
//!   miss) and a write atomically replaces the slot through the manager.
//! - Traces: with `LAND_REACTOR_BUILD=1`, one `[land-reactor-build]
//!   frontend-cache ...` line per decision (hit, repair, miss, skip, gc) to
//!   stderr, and fixed-size hit/repair/miss/skip/pruned counters
//!   (`Counters::Snapshot`).
//!
//! ## Limits
//!
//! - The fingerprint is conservative, not minimal: every non-generated file
//!   under `Element/Sky` (excluding `Target*`, `node_modules`, `.astro`,
//!   `.turbo`, `.git`, `Test`, `Documentation`), `Element/Wind/Source`,
//!   `Element/Worker/Target`, the compiled Rest tree (`out`, extensions,
//!   product.json, extensions.manifest.json, node_modules.asar and
//!   node_modules), the frontend-shaping environment variables and the explicit
//!   test-build identity (`Environment::Test_Build`: mode, normalized roots and
//!   harness), plus the `Maintain` binary's size/mtime. A rebuild of the
//!   generator is a conservative miss.
//! - A time-based development `Increment` (`__INCREMENT__` and `Increment`
//!   unset with `NODE_ENV` not `production`) embeds the current time in the
//!   pages, so the stage is uncacheable and always runs (`skip`).
//! - Output validity is a metadata manifest (relative path, kind, size), not a
//!   content digest: the 1.6 GB `Target/frontend` tree is not re-hashed on
//!   every build; content changes that preserve a file's size are not detected,
//!   while input changes and missing/altered-size files are.
//! - The record is one small manager entry with no read-modify-write;
//!   concurrent frontend builds each publish a complete entry and the last
//!   rename wins. The manager's collection lock guards only the temp sweep,
//!   which removes stale `.land-cache-*` temp files older than
//!   `LAND_REACTOR_FRONTEND_CACHE_TEMP_GRACE_SECS` (default 300 s) while
//!   protecting the just-written slot. The retired `frontend.rec` marker file
//!   is inert and ignored.
//! - Does not run or own the Sky/Astro build, the Rest tree or the
//!   materialization; callers pass them as `Full` and `Materialize`.
//!
//! Because: `Maintain Build` and `Maintain Run` both rebuild the Sky pages
//! (`pnpm run prepublishOnly --filter=@codeeditorland/sky --force`) and copy
//! `Sky/Target`, the compiled Rest tree and the Worker runtime into
//! `Mountain/Target/frontend` before Tauri validates `frontendDist`; both are
//! pure functions of those inputs, so an unchanged tree need not be rebuilt or
//! copied again.

pub mod Fingerprint;

pub mod Marker;

pub mod Outputs;

pub mod Run;

pub mod Sky_Digest;

#[cfg(test)]
mod Tests {
	include!("Frontend/Tests.rs");
}
