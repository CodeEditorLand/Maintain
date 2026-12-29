//! # Build::Package: one typed portable-package and export-ledger emitter
//!
//! ## Contract
//!
//! - Declares the one owner for portable-package derivation, materialization,
//!   manifests and checksums: `Schema` (the `land.portable-package/v1`
//!   manifest, typed source, verification report and `land.package-ledger/1`
//!   row types), `Source` (plan -> typed `Package_Source` derivation), `Copy`
//!   (safe `app/` staging, symlink/junction dereference and replacement),
//!   `Digest` (content digest of every copy input and of the complete `app/`
//!   tree), `Stage` (derive -> cached copy -> manifest -> atomic write ->
//!   verify), `Checksum`
//!   (deterministic sorted SHA-256 sums), `Emit` (plan projection, counts,
//!   hashes and atomic `BUILD.json`/`SHA256SUMS.txt` writing), `Verify`
//!   (read-only package verification), `Ledger` (typed export-ledger
//!   projection) and `Probe` (hardened manifest-digest and fresh-verification
//!   probe).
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

pub mod Checksum;

pub mod Emit;

pub mod Verify;

pub mod Ledger;

pub mod Probe;

pub mod CLI;

#[cfg(test)]
mod Tests;
