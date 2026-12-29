//! # KnowledgeDCE: the DCE path contract, deterministic JSON helpers and digest-only ingest
//!
//! ## Contract
//!
//! - `Contract`: the `knowledge-dce/5` machine version, source paths, output
//!   paths and canonical certificate identity.
//! - `JSON`: deterministic sorted-key JSON, canonical digests, SHA-256, text
//!   read and write-if-changed helpers.
//! - `Digest`: `Digests_Only` (the exact ingest digest map without parsing or
//!   re-reading unchanged files) and `Fact_Text` (the canonical JSON text of
//!   one store-backed Rest fact table).
//! - `MUST` stay Maintain-free; Maintain's `KnowledgeDCE` owns the full ingest,
//!   graph, decisions, plan, run, check and validation, and the `Implementation`
//!   leaf crate reaches `Digest`/`Contract`/`JSON` here.
//!
//! ## Limits
//!
//! - Pure constants and helpers only; no parsing or decision logic lives here.

pub mod Contract;

pub mod Digest;

pub mod JSON;
