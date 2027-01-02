//! # Provenance: the manifest shape, policy vocabulary and declared digests
//!
//! ## Contract
//!
//! - `Contract`: paths, schema tags, the closed policy vocabulary and the
//!   `Is_Build_Only`/`Expected_*` predicates shared by Maintain's provenance
//!   manifest, checks and registry validation.
//! - `Model`: the `Land.Provenance/1` manifest shape (`Manifest`, `Entry`,
//!   `Digest_Row`).
//! - `Digest`: deterministic SHA-256 of files, trees, globs and declared rows,
//!   stage-cache declared-input/output identities, the freshness resolvers for
//!   canonical certificates, and one run's memoized `Session` of input, output,
//!   section and certificate-row digests.
//! - `Merkle`: content-addressed Merkle digest tree over provenance rows
//!   (leaf/section/subtree/root digests, changed-subtree comparison and the
//!   bounded node cache keyed by semantic content), used for certificate and
//!   manifest section verification without changing any recorded digest.
//! - `MUST` stay Maintain-free; Maintain's `Provenance` owns the in-memory
//!   manifest build and JSON render, check, prune and shard helpers, and the
//!   `Implementation` leaf crate reads `Digest` here.
//!
//! ## Limits
//!
//! - The tree/glob/file digest algorithms are owned by `Hosted::Digest::Tree`;
//!   `Digest` only classifies ledger declarations and delegates.

pub mod Contract;

pub mod Digest;

pub mod Merkle;

pub mod Model;
