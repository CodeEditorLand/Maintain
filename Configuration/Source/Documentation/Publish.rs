//! # Documentation::Publish: per-Element static publish metadata and verification
//!
//! ## Contract
//!
//! - `Host::Fn`: per-tree published base URL mapping (`aggregate` ->
//!   `rust.documentation.editor.land`, Element ->
//!   `rust.documentation.<lowercase>.editor.land`).
//! - `Manifest::Fn`: typed per-tree publish manifest (base URL, root-relative
//!   doc directory, `_headers`/cache policy digest, file/digest inventory,
//!   aggregate index links, content-addressed `Cache_Key`).
//! - `Cache::Record`/`Current`/`Expected`: recorded manifest metadata in the
//!   shared `Hosted::Cache::Manager` namespace `maintain-documentation-publish`.
//! - `Verify::Fn`: proves publish layout, headers, file hashes, aggregate links
//!   and recorded-manifest equality for one tree without merging per-Element
//!   trees or sharing cargo target directories.
//!
//! ## Limits
//!
//! - One tree per call; no network access, no Cloudflare API and no writes to
//!   the published trees.

pub mod Cache;

pub mod Cross;

pub mod Gc;

pub mod Host;

pub mod Manifest;

pub mod Repair;

pub mod Verify;
