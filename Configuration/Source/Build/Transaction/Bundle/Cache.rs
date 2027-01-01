//! # Build::Transaction::Bundle::Cache: content-addressed skip cache for the workbench bundle stage
//!
//! ## Contract
//!
//! - `Run::Fn(Root, Request, Out_Directory, Out_Rel, Generator, Env, Full,
//!   Validate)`: with `LAND_REACTOR_BUILD=1`, computes a content fingerprint
//!   over the bundle stage inputs (`Fingerprint`: the request document, the
//!   resolved bundle-shaping environment and the semantic bundler generator
//!   version), and when the recorded marker for that fingerprint still matches
//!   the output manifest digest (`Validate`) and every output file (`Outputs`),
//!   skips `Full` (the `Rest WorkbenchBundle` invocation plus manifest
//!   validation) and returns the validated manifest digest. When the marker
//!   matches but output files or the manifest are missing or altered, restores
//!   them from the content-addressed objects (`Outputs::Restore`) and returns
//!   the re-validated manifest digest; otherwise runs `Full` unchanged and
//!   records the marker and objects on success.
//! - `MUST` leave the default (env unset) path byte-identical: `Run::Fn` calls
//!   `Full` directly without reading or writing the cache or hashing inputs.
//! - `MUST` never fail a build because cache I/O failed: a missing, malformed
//!   or unwritable marker or blob is a miss and `Full` still runs.
//! - `MUST` return `Full` errors unchanged and never record a marker for a
//!   failed run; a `Validate` error on a cached candidate is a miss or repair,
//!   never a build failure.
//! - Cache location: `Hosted::Cache::Layout::Resolve(workspace, Kind::Bundle)`:
//!   `LAND_REACTOR_BUNDLE_CACHE` when set (absolute or relative to the
//!   workspace root), else `<Hosted::Cache::Shared::Root>/bundle-cache` (the
//!   shared main-checkout `Target/build-reactor/bundle-cache`, overridden by
//!   `LAND_REACTOR_BUNDLE_CACHE` or `LAND_SHARED_CACHE`); one typed
//!   `Hosted::Cache::Manager` entry per fingerprint lives under
//!   `entries/maintain-bundle/...` (namespace `maintain-bundle`, name and
//!   source the fingerprint, producer `FORMAT`), replaced atomically through
//!   the manager, and output bytes live under `objects/<sha256>` through the
//!   shared `Hosted::Cache::Object` owner.
//! - Collection uses the shared `Hosted::Cache::Collect::Run` policy to keep
//!   the just-recorded entry and at most
//!   `LAND_REACTOR_BUNDLE_CACHE_MAX_RECORDS` (default 8, `0` unbounded) newest
//!   records, sweep orphan `objects/` entries and prune only stale
//!   `.land-cache-*` / atomic-write temp files older than
//!   `LAND_REACTOR_BUNDLE_CACHE_TEMP_GRACE_SECS` (default 300 s).
//! - Traces: with `LAND_REACTOR_BUILD=1`, one `[land-reactor-build]
//!   bundle-cache ...` line per decision (hit, repair, miss, skip, gc) to
//!   stderr, and fixed-size hit/repair/miss/skip/pruned counters
//!   (`Counters::Snapshot`).
//!
//! ## Limits
//!
//! - The fingerprint is conservative, not minimal: the request fields and cache
//!   key, the selected bundle-shaping environment names, the explicit
//!   test-build identity (`Environment::Test_Build`: mode, normalized roots and
//!   harness) and the semantic bundler generator version
//!   (`Fingerprint::GENERATOR`). Rebuilding the Rest binary with unchanged
//!   bundler semantics keeps the cache warm; bump `GENERATOR` when bundler
//!   semantics change.
//! - The compiled Rest tree is covered by `Request.Source_Digest` (Rest's
//!   `out`, extensions, product, manifest and asar digests), computed by the
//!   caller before the request is written.
//! - Output validity is Rest's manifest plus the SHA-256 of every listed file
//!   and of the manifest text itself, not a fresh scan of unlisted files in
//!   `Out_Directory`; Rest publishes `Out_Directory` atomically, so an unlisted
//!   extra file is ignored. Missing or altered listed files and manifest are
//!   repaired from verified objects.
//! - Repairs write output files through a sibling temp and remove it on
//!   failure; a crash between write and rename can leave one hidden temp file
//!   in `Out_Directory`, which the next full Rest publish replaces.
//! - Records are content-addressed and written atomically through the shared
//!   manager; the manager's lock guards only collection/refresh. Each run holds
//!   an advisory slot lease so concurrent collection never evicts the entry
//!   under an in-flight hit, repair or capture. Orphan blob collection only
//!   removes objects older than the grace period, so a concurrent capture is
//!   never robbed of a fresh blob. A concurrent eviction can at worst force the
//!   other build's repair to fall back to `Full`.
//! - Does not run or own the Rest bundler or manifest schema; the caller passes
//!   `Full` and `Validate`.
//!
//! Because: `Rest WorkbenchBundle` bundles the whole compiled workbench with
//! Rolldown on every bundled `Maintain Build`, while the published bundle is a
//! pure function of the request (which already carries a content cache key and
//! compiled-tree source digest) and the Rest binary.

pub mod Fingerprint;

pub mod Marker;

pub mod Outputs;

pub mod Run;

#[cfg(test)]
mod Tests {
	include!("Cache/Tests.rs");
}
