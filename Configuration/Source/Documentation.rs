//! # Documentation: the rustdoc trees of the Elements
//!
//! ## Contract
//!
//! - `Schema index`: declares `Publish`, `Render`, `Run` and `Verify`; the
//!   primitives `Active`, `Header`, `Policy`, `Scope`, `Tree` and `Verb` live
//!   in the `DocumentationCore` leaf crate and are reached through
//!   `::DocumentationCore::<Module>`.
//! - `MUST` build one rustdoc tree per Rust Element in its own target directory
//!   and one cheap aggregate index tree from the per-tree outputs (mechanism:
//!   `Scope`, `Render::Step` and `Render::Aggregate`).
//! - `MUST` key each tree's render on content digests of its inputs and skip a
//!   tree whose recorded output is current (mechanism: `Render::Input`,
//!   `Render::Identity` and `Render::Step` over `Hosted::Stage::Cache`).
//! - `MUST` key each crate and item page inside the tree's own target-dir on
//!   its semantic source digest so only changed crates render and unchanged
//!   crate/shared/item outputs are reused from the verified cache (mechanism:
//!   `Render::Crate` and `Render::Item` over the per-Element
//!   `Documentation/Rust/debug/doc-cache` manager).
//! - `MUST` schedule only affected trees on bounded lanes capped by measured
//!   memory while preserving each Element's separate `Documentation/Rust`
//!   target directory (mechanism: `Render::Schedule` and `Render::Within`).
//! - `MUST` cache passing verification outcomes per tree keyed by the tree's
//!   input digest, active rustdoc version, `_headers` policy and verified
//!   output files, never cache failures, and keep a full uncached verification
//!   path for release (mechanism: `Verify::Identity`, `Verify::Fn` and
//!   `Verify::Full::Fn` over `Validate::Incremental`).
//! - `MUST` own one typed static publish manifest per tree (base URL mapping
//!   `rust.documentation.editor.land` and
//!   `rust.documentation.<element>.editor.land`, `_headers` policy digest,
//!   sorted file/digest inventory, aggregate index links and content-addressed
//!   cache key) and verify publish layout, headers, hashes, aggregate links and
//!   the recorded manifest without merging per-Element trees (mechanism:
//!   `Publish::Host`, `Publish::Manifest`, `Publish::Cache` and
//!   `Publish::Verify` called from `Verify`).
//! - `MUST` keep per-tree rustdoc shared metadata (`crates.js`, `src-files.js`,
//!   `index.html`, `search.index`, `static.files`) complete across partial
//!   crate renders, falling back to a full clean render when stale or missing,
//!   and verify aggregate index links plus every per-Element publish manifest
//!   across all trees for full-scope `Verify` (mechanism:
//!   `Render::Crate::Shared_Complete` and `Publish::Cross`).
//! - `MUST` emit GC/repair/cross verification stage records folded into the
//!   shared `Performance::Metrics` Documentation row and budget rows, and
//!   report cross failures per tree in `Verify` output (mechanism:
//!   `Render::Gc`, `Publish::Repair`, `Publish::Cross` and
//!   `Run::Verify_Cross`).
//! - `MUST` validate every published host/base URL through
//!   `Publish::Host::Validate` (`rust.documentation.editor.land` and
//!   per-Element `rust.documentation.<lowercase>.editor.land`), require the
//!   `_headers` cache-control policy (`public, max-age=0, must-revalidate` for
//!   HTML and `public, max-age=31536000, immutable` for `/static.files/*` and
//!   `/search.index/*`) in every manifest and verification, and never hand-edit
//!   generated rustdoc (mechanism: `Publish::Cache_Policy`,
//!   `Publish::Manifest`, `Publish::Verify`).
//! - `MUST` keep one recorded publish manifest per tree slot, treat legacy or
//!   tampered cached manifests as unrecorded, prune removed/invalid manifests
//!   through `Publish::Gc`, and re-record current trees through `Verify` or
//!   `Repair` (mechanism: `Publish::Cache`, `Publish::Gc`, `Publish::Repair`).
//! - `MUST` select full uncached verification for `--Full`/`--Release` (CLI
//!   `Documentation` or `Run::Verify`) and emit one
//!   `Maintain.Documentation.Verify.<tree>` stage record per tree with cache
//!   hit/miss/uncached, why-rebuilt and success for `Performance::Metrics`
//!   aggregation (mechanism: `CLI::Run::Generate::Documentation`,
//!   `Run::Verify`, `Verify::Fn` and `Verify::Full::Fn`).
//! - `MUST` pass `--target-dir` on the argv so a crate's own `Target` setting
//!   cannot redirect output (mechanism: `Render::Build` argument list).
//! - `MUST` compare a tree against the active nightly's rustdoc version and the
//!   current `_headers` policy, not choose a toolchain (mechanism: `Active::Fn`
//!   and `Verify::Fn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Render` owns the build, `Run`
//!   owns the verb and `Verify` owns the read-only check.
//!
//! Because: a shell loop left no verb to re-run, no plan to review and no
//! record of which tree failed.
//!
//! Schema index: `Documentation` declares the documentation context.

pub mod Publish;

pub mod Render;

pub mod Run;

pub mod Verify;
