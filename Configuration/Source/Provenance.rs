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
//!   generation-ledger view (`Registry::Ledger::Fn()`).
//! - `Manifest::Build::Fn(&Root)`: compute the fresh manifest from the ledger
//!   rows and the current bytes on disk in memory; no digest is ever authored
//!   by hand and no manifest is persisted in the derived store.
//! - `Manifest::Build_From` computes the same over an explicit ledger view;
//!   `Manifest::JSON` renders the deterministic canonical text for in-memory
//!   digests (for example the gate stage's manifest digest).
//! - `Check::Fn(&Root)`: verify generator metadata, policy consistency,
//!   certificate links and freshness, generated output banners and coverage;
//!   return one `Finding` per invalid or stale item with the row's exact
//!   regeneration command. `Check::Fn_From`/`Fn_With`/`Fn_From_With` and
//!   `Fn_From_With_Shards` read derived sections or shard results through one
//!   verified `Store::Derived::Read::Snapshot`; `Check::Coverage` classifies
//!   every non-retired ledger row as certificate-covered, gate-covered,
//!   directive-only or uncovered.
//! - `Header::Fn`: the one banner check shared by the generation gate and the
//!   provenance check; accepts an unversioned banner or the exact
//!   `Hosted::Provenance` versioned spelling.
//! - `Prune::Outcomes`: one bounded `Prune_With_Dead_Except` pass over the
//!   provenance verification namespaces (`maintain-provenance-shard`,
//!   `maintain-provenance-check`, `maintain-provenance-certificate`); active
//!   shard names, the single check slot and registry certificate generator
//!   IDs are kept while retired/corrupt/excess rows are evicted.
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
//! - Certificate freshness proves recorded bytes changed since a generator's
//!   certificate was written; generation freshness for gate-only rows stays
//!   with each generator's `--DryRun` and gate, and semantic re-derivation
//!   stays with its own check (KnowledgeDCE, FactKeys, Template, TauriSurface,
//!   Codegen, ...).
//! - A `BuildOnly` output under `Target/` is recorded but never required to
//!   exist.
//!
//! Because: the generation ledger already names every generator; the
//! in-memory manifest adds real content digests, versions, schemas and exact
//! regeneration commands without a second registry or a derived manifest
//! kind in `Target/Knowledge.redb`.

pub mod Header;

pub mod Manifest;

pub mod Check;

pub mod Prune;

pub mod Shard;
