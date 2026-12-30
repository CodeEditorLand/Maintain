//! # KnowledgeDCE: the knowledge-driven build-time DCE machine, in Rust
//!
//! ## Contract
//!
//! - The Rust replacement for `Script/KnowledgeDCE.mjs` and
//!   `Script/CheckKnowledgeDCE.mjs`: one pipeline that ingests the facts Land
//!   already owns, joins them into a knowledge graph, evaluates the per-profile
//!   and per-flavor-overlay decisions, and emits the content-addressed DCE plan
//!   plus its certificate.
//! - `Ingest`: read the eight direct sources, the generated profile
//!   environments and the five Rest fact tables, using the Rust owners of the
//!   generated mirrors and OXC for the authored TypeScript facts. The path
//!   contract, deterministic JSON helpers and digest-only ingest
//!   (`Digests_Only`, `Fact_Text`) live in the lower
//!   `::Generator::KnowledgeDCE` owner.
//! - `Graph`: join capabilities, overlays, route mirrors, define rows, profile
//!   descriptors and Rest fact counts into one graph.
//! - `Decide`: evaluate every profile and every profile x tier-changing overlay
//!   (tiers, defines, dispatch, dead branches, host/assets).
//! - `Services`: call `crate::ServiceGraph` for the static DI service graph and
//!   reduce it to the compact per-sides prune view.
//! - `Plan`: assemble the `knowledge-dce/5` plan; `Validate`: the seventeen
//!   structural invariants; `Render`: the generated `RouteDispatch.ts` helper.
//! - `Run`: the five keyed stages, write-if-changed and the certificate/state
//!   chain; `Run::Fn_Ingested`: the same shell over a caller-owned `Ingested`
//!   snapshot (used by `Derivation::KnowledgeDCE::Domain` so its fingerprint
//!   and derive share one ingest); `Check`: recompute in memory and report
//!   stale or missing artifacts.
//!
//! ## Limits
//!
//! - Output paths and schema are unchanged from the JavaScript machine:
//!   `.config/land/generated/knowledge-dce/{Plan,Certificate,State}.json` and
//!   `Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated/
//!   RouteDispatch.ts`.
//! - The service-graph stage key uses the Rust `ServiceGraphVersion` instead of
//!   the SHA-256 of the retired `Script/ServiceGraph.mjs`; the plan bytes are
//!   unchanged.
//!
//! ## Reuse
//!
//! - Every child is `pub`, so other Rust consumers can read the same facts:
//!   `Values`/`Graph`/`Decisions` for the cross product of profiles, overlays,
//!   tiers and defines; `Run::Fn`/`Run::Fn_Ingested` + `Check::Fn` for a gate;
//!   `Decide::DecideOne` for one profile; `Graph::JSON` for a content-addressed
//!   fact view.
//! - The compiled-in tier table, profile descriptors, IPC route tables and
//!   define vocabulary are the single Rust sources; no generated TS mirror is
//!   parsed for values.

pub mod Check;

pub mod Decide;

pub mod Derive;

pub mod Graph;

pub mod Ingest;

pub mod Parse;

pub mod Plan;

pub mod Render;

pub mod Report;

pub mod Rows;

pub mod Run;

pub mod Services;

pub mod Validate;

pub mod Values;
