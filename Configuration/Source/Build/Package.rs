//! # Build::Package: one typed portable-package and export-ledger emitter
//!
//! ## Contract
//!
//! - Declares the one owner for portable-package manifests and checksums:
//!   `Schema` (the `land.portable-package/v1` manifest, facts, verification
//!   report and `land.package-ledger/1` row types), `Checksum` (deterministic
//!   sorted SHA-256 sums), `Emit` (plan projection, counts, hashes and
//!   `BUILD.json`/`SHA256SUMS.txt` writing), `Verify` (read-only package
//!   verification), `Ledger` (typed export-ledger projection) and `Probe`
//!   (hardened manifest-digest and fresh-verification probe).
//! - `CLI` exposes the same owner as `Maintain Build Package
//!   Emit|Verify|Probe|Ledger`; the `.notes` copy driver calls `Emit` instead
//!   of hand-writing either manifest file, and external verifiers and ledger
//!   generators consume `Verify --JSON` and `Ledger --JSON`.
//! - `MUST` keep plan resolution in `Build::Resolution::Plan` and the build
//!   export driver in `Build::Driver::Export`; this child only projects their
//!   facts into the package wire documents.
//! - `MUST NOT` duplicate the manifest schema, checksum line format or path
//!   normalization in a script; one schema and one emitter own them.
//!
//! ## Limits
//!
//! - Does not copy files, run a build, sign an installer or publish a release.
//! - JSON is written only at the portable-package boundary (`BUILD.json`) and
//!   the human-readable `.notes` ledger projection; internal derived knowledge
//!   stays in typed rows rather than a new JSON database.
//!
//! Schema index: `Build::Package` declares the packaging manifest owner.

pub mod Schema;

pub mod Checksum;

pub mod Emit;

pub mod Verify;

pub mod Ledger;

pub mod Probe;

pub mod CLI;

#[cfg(test)]
mod Tests;
