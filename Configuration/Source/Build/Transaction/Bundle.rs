//! # Build::Transaction::Bundle: the Rest workbench bundle handoff
//!
//! ## Contract
//!
//! - `Request`: the `land.rest.bundle.request.v1` document written to
//!   `Element/Rest/Target/Bundle/request-<buildID>.json`.
//! - `Ensure(LandRoot, Decision, Environment, Rest, Release) -> Type<Handoff>`:
//!   computes the compiled Rest source digest and request cache key, writes the
//!   request, runs `Rest WorkbenchBundle --Request <path> --Out
//!   Element/Rest/Target/Bundle/<buildID>/<variant>`, validates the emitted
//!   manifest's schema, base, files, sha256 hashes, entry and runtime root,
//!   inserts `LAND_REST_BUNDLE_MANIFEST`, `LAND_REST_BUNDLE_DIR`,
//!   `LAND_REST_BUNDLE_VARIANT`, `LAND_REST_BUNDLE_BASE`,
//!   `LAND_REST_BUNDLE_BUILD_ID` and the cache/manifest digests into
//!   `Environment`, and returns the handoff.
//! - `Cache`: with `LAND_REACTOR_BUILD=1`, `Ensure` routes the Rest invocation
//!   and manifest validation through `Cache::Run::Fn`, which skips the Rest
//!   bundler when the request fingerprint and validated manifest still match,
//!   repairs missing or altered outputs from content-addressed blobs, and
//!   otherwise runs the unchanged stage and records the marker. With the env
//!   unset the cache is bypassed and the path is unchanged.
//! - `MUST` refuse a non-bundled decision, a missing compiled Rest tree, a
//!   non-zero Rest exit, an unknown manifest schema, a missing or mismatched
//!   file/hash, and a missing or unlisted entry (mechanism: `Result` and the
//!   validation helpers).
//! - `MUST` require, in bundled mode, a manifest `base` equal to the plan base
//!   and a safe `runtime.vscodeFileRoot` under that base (mechanism:
//!   `Validate_Manifest` and `Safe_URL_Path`).
//! - `MUST` pass the same request and output paths to Rest that the request
//!   names (mechanism: `Request_Path`, `Out_Directory`).
//!
//! ## Limits
//!
//! - Does not implement Rest's compiler, graph plan or bundler; it invokes the
//!   Rest binary and validates its manifest.
//! - Does not scan entry/chunk text for undeclared `/Static/Application/vs/**`
//!   imports beyond the manifest's `runtime.vscodeFileRoot` check; Rest owns
//!   the bundle graph.
//! - Does not require the optional receipt file; the manifest is the handoff
//!   Sky consumes.
//!
//! Because: the Rest–Sky protocol makes Maintain the validator between Rest's
//! atomic publish and Sky's page build, so one module owns the request, the
//! Rest invocation, the manifest checks and the explicit environment handoff.

pub mod Contract;

pub mod Handoff;

pub mod Cache;
