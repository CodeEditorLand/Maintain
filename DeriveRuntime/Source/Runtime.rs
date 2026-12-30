//! # DeriveRuntime::Runtime: what a construction could execute
//!
//! ## Contract
//!
//! - `Schema index`: declares `Extract` (cache reader), `Project` (runtime
//!   records) and `Resolve` (pin check).
//! - `MUST` resolve a runtime from what is on disk, with no network lookup
//!   (mechanism: `Extract` reads a cache text and `Resolve` reads entries).
//! - `MUST NOT` claim a digest identity: the cache records a version string,
//!   not an artifact digest (mechanism: record fields carry no digest).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Extract`, `Project` and
//!   `Resolve` own the records and the check.
//!
//! Because: a construction cannot claim reproducibility while its runtime is
//! named by a major version and its cache is keyed the same way.
//!
//! Schema index: `Runtime` declares its child modules.

#[path = "Runtime/Extract.rs"]
pub mod Extract;

#[path = "Runtime/Project.rs"]
pub mod Project;

#[path = "Runtime/Resolve.rs"]
pub mod Resolve;
