//! # Provenance: generated-artifact provenance, digests and freshness
//!
//! ## Contract
//!
//! - `Model`, `Contract` and `Digest` live in the lower
//!   `::Generator::Provenance` owner: the `Land.Provenance/1` manifest shape
//!   (`Manifest`, `Entry`, `Digest_Row`), the paths/schema tags/policy
//!   vocabulary, and the declared file/tree/glob/section digests with the
//!   certificate freshness resolvers.
//! - Maintain's `Model` rows are keyed by the `ID` columns of the typed
//!   generation-ledger view (`Registry::Ledger::Fn()`), whose derived rows are
//!   published as `Target/Knowledge.redb#DerivedGenerationRegistry`.
//! - `Manifest::Build::Fn(&Root)`: compute the full manifest from the ledger
//!   rows and the current bytes on disk; no digest is ever authored by hand.
//! - `Check::Fn(&Root)`: verify generator metadata, policy consistency,
//!   certificate links, declared headers, and every recorded input/output
//!   digest; return one `Finding` per stale or drifted item with the exact
//!   regeneration command.
//! - `Manifest::Build_From`/`Read_With` and `Check::Fn_With`/`Fn_From_With`
//!   read every derived section a call names through one verified
//!   `Store::Derived::Read::Snapshot`; `Run::Fn` shares one snapshot across the
//!   check findings and the stored manifest.
//! - `Header::Fn`: the one banner check shared by the generation gate and the
//!   provenance check; accepts an unversioned banner or the exact
//!   `Hosted::Provenance` versioned spelling.
//! - `Domain`: the shared `Hosted::Derivation::Domain` adapter; `Run::Fn`
//!   derives through `Hosted::Derivation::Machine` and emits the manifest
//!   through its write-if-changed `Artifacts` projection.
//! - `Shard`: per-shard Merkle roots over `Store::Shard` members and per-shard
//!   verification outcomes through the shared `Validate::Incremental` ledger
//!   (Stage `Maintain.Provenance.Shard`); unchanged shards replay a verified
//!   pass and only changed shards recompute, with full-store `Verify`
//!   equivalence, deterministic digests and typed `Shard_Result` rows.
//! - `MUST NOT` invent a digest for a symbolic input (for example
//!   `Common::Route::Swallow` or a `Product*` environment variable); those rows
//!   are recorded as `Kind:"Symbolic"` with an empty `SHA256` and are never
//!   compared.
//!
//! ## Limits
//!
//! - Digest freshness proves the bytes changed since the manifest was written;
//!   semantic re-derivation stays with each generator's own certificate/check
//!   (KnowledgeDCE, FactKeys, Template, TauriSurface, Codegen, ...).
//! - A `BuildOnly` output under `Target/` is recorded but never required to
//!   exist.
//!
//! Because: the generation ledger already names every generator; the
//! provenance manifest adds real content digests, versions, schemas, exact
//! regeneration commands and commit policy without a second registry.

pub mod Header;

pub mod Manifest;

pub mod Check;

pub mod Report;

pub mod Domain;

pub mod Run;

pub mod Shard;
