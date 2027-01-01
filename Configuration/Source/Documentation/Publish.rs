//! # Documentation::Publish: per-Element static publish metadata and verification
//!
//! ## Contract
//!
//! - `Host::Fn`: per-tree published base URL mapping (`aggregate` ->
//!   `rust.documentation.editor.land`, Element ->
//!   `rust.documentation.<lowercase>.editor.land`).
//! - `Host::Validate`: proves a base/link URL is exactly that host mapping on
//!   `editor.land` over HTTPS.
//! - `Manifest::Fn`: typed per-tree publish manifest (base URL, root-relative
//!   doc directory, `_headers` text/digest, typed `Cache_Policy`, sorted
//!   file/digest inventory, aggregate index links, content-addressed
//!   `Cache_Key`).
//! - `Cache_Policy::From_Headers`: validates the `_headers` policy text carries
//!   CORS, frame-ancestor CSP, `! X-Frame-Options`, revalidating HTML and
//!   immutable static/search-index cache-control rules, and returns the typed
//!   policy carried in every manifest.
//! - `Cache::Record`/`Current`/`Expected`: recorded manifest metadata in the
//!   shared `Hosted::Cache::Manager` namespace
//!   `maintain-documentation-publish`; `Record` replaces the one slot per tree,
//!   and `Expected` requires matching schema, tree, producer and entry source
//!   identity.
//! - `Gc::Fn`: prunes publish manifests for removed trees,
//!   corrupt/foreign/legacy payloads and payloads whose `Cache_Key` or producer
//!   disagrees with the entry identity; removed/corrupt covered-tree manifests
//!   are then re-recorded by `Verify` or `Repair`.
//! - `Verify::Fn`: proves publish layout, host mapping, `_headers`/cache
//!   policy, sorted non-empty inventory hashes, complete shared rustdoc
//!   metadata for Element trees, aggregate links and recorded-manifest equality
//!   for one tree without merging per-Element trees or sharing cargo target
//!   directories.
//!
//! ## Limits
//!
//! - One tree per call; no network access, no Cloudflare API and no writes to
//!   the published trees.

pub mod Cache;

pub mod Cache_Policy;

pub mod Cross;

pub mod Gc;

pub mod Host;

pub mod Manifest;

pub mod Repair;

pub mod Verify;
