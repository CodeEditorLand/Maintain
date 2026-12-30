//! # Build::Package: one typed portable-package and export-ledger emitter
//!
//! ## Contract
//!
//! - Declares the one owner for portable-package derivation, materialization,
//!   manifests and checksums: `Schema` (the `land.portable-package/v1`
//!   manifest, typed source, verification report and `land.package-ledger/1`
//!   row types), `Source` (plan -> typed `Package_Source` derivation), `Copy`
//!   (digest-keyed incremental `app/` staging: hardlink reuse of unchanged
//!   files, copy of changed/new files, dropped deleted files, symlink/junction
//!   dereference and atomic directory swap), `Digest` (content-addressed copy
//!   plan, per-file digests and the complete `app/` tree digest with bounded
//!   ordered-pool hashing), `Stage` (derive -> cached incremental copy ->
//!   full-stage cache hit or manifest write-if-changed -> known-digest verify),
//!   `Checksum` (deterministic sorted
//!   SHA-256 sums with known-digest reuse), `Emit` (plan projection, counts,
//!   hashes and write-if-changed `BUILD.json`/`SHA256SUMS.txt`), `Verify`
//!   (read-only package verification), `Ledger` (typed export-ledger
//!   projection) and `Probe` (hardened manifest-digest and fresh-verification
//!   probe).
//! - `Cache` owns bounded GC/pruning, cross-owner invalidation and corruption
//!   recovery for the two package stage-cache namespaces through
//!   `Hosted::Stage::Cache` (`Collect_With_Dead`, `Manager_Of`) and
//!   `Hosted::Cache::Manager` only.
//! - `CLI` exposes the same owner as `Maintain Build Package
//!   Stage|Verify|Probe|Ledger`; `Stage` derives and materializes the package
//!   from `--Profile` (or the caller's `--PackageRoot`/`--BuiltRoot`/
//!   `--ExePath`), and external verifiers and ledger generators consume `Verify
//!   --JSON` and `Ledger --JSON`. `Maintain Build --Profile <p> --Package`
//!   reaches the same `Stage` owner from the legacy and export build paths; no
//!   facts JSON hand-off or external copy driver exists.
//! - `MUST` keep plan resolution in `Build::Resolution::Plan` and the build
//!   export driver in `Build::Driver::Export`; this child only projects their
//!   facts into the package wire documents.
//! - `MUST NOT` duplicate the manifest schema, checksum line format or path
//!   normalization in a script; one schema and one emitter own them.
//!
//! ## Limits
//!
//! - Does not run a build, sign an installer or publish a release.
//! - JSON is written only at the portable-package boundary (`BUILD.json`) and
//!   the human-readable ledger report projection; internal derived knowledge
//!   stays in typed rows rather than a new JSON database.
//!
//! Schema index: `Build::Package` declares the packaging manifest owner.

pub mod Schema;

pub mod Source;

pub mod Copy;

pub mod Digest;

pub mod Stage;

pub mod Cache;

pub mod Checksum;

pub mod Emit;

pub mod Verify;

pub mod Ledger;

pub mod Probe;

pub mod CLI;

#[cfg(test)]
mod Tests;
