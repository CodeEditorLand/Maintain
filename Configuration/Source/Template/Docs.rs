//! # Template::Docs: verification of authored Element/GitHub docs links and counts
//!
//! ## Contract
//!
//! - `Verify::Fn(LandRoot) -> Result<(), String>`: verifies authored
//!   `Element/<Name>/README.md` and `Documentation/GitHub/*.md` reference links
//!   and derived Element count mentions against the canonical Element
//!   directories and repository URLs, verifies the generated
//!   `Element/README.md` card count/links against `Template::Registry::{Names,
//!   Emoji}`, verifies the GitHub coverage matrix derived counts and
//!   fact/certificate-derived gap register through
//!   `ToolsCore::CoverageMatrix::Verify_At`, and detects stale Template index,
//!   Manual tree and CoverageMatrix `--Fix` cache markers (input digest or
//!   output mismatch) without writing any file or cache entry. Emits one
//!   `Maintain.Documentation.Publish.Docs` Stage record so
//!   `Performance::Metrics` folds the verification outcome into the
//!   Documentation Publish fields and `Documentation::Publish::Cross` can call
//!   the same owner as an additional publish-verification failure.
//! - `Verify::Verify(LandRoot) -> Result<Outcome, String>`: the pure read-only
//!   outcome with checked README/GitHub file, link, count and cache counts and
//!   every failure cause.
//!
//! ## Limits
//!
//! - Read-only: never edits authored docs, generated docs, rustdoc trees or
//!   cache markers; per-Element rustdoc publishing layout is untouched.
//! - Reuses the existing source owners and caches; no parallel metadata table
//!   or cache is introduced.

pub mod Verify;
