//! # Provenance: the manifest shape, policy vocabulary and declared digests
//!
//! ## Contract
//!
//! - `Contract`: paths, schema tags, the closed policy vocabulary and the
//!   `Is_Build_Only`/`Expected_*` predicates shared by Maintain's provenance
//!   manifest, checks and registry validation.
//! - `Model`: the `Land.Provenance/1` manifest shape (`Manifest`, `Entry`,
//!   `Digest_Row`).
//! - `Digest`: deterministic SHA-256 of files, trees, globs and declared
//!   rows, stage-cache declared-input/output identities, and the freshness
//!   resolvers for canonical certificates.
//! - `MUST` stay Maintain-free; Maintain's `Provenance` owns the manifest
//!   build, check, domain and run, and the `Implementation` leaf crate reads
//!   `Digest` here.
//!
//! ## Limits
//!
//! - The tree/glob/file digest algorithms are owned by `Hosted::Digest::Tree`;
//!   `Digest` only classifies ledger declarations and delegates.

pub mod Contract;

pub mod Digest;

pub mod Model;
