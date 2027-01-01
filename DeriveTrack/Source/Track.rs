//! # DeriveTrack::Track: one dispatcher into its selection algebra
//!
//! ## Contract
//!
//! - `Schema index`: declares `Extract` (the structural reader) and `Project`
//!   (the selection records).
//! - `MUST` read the outer `match` on the method name only, so a nested
//!   handler-internal match cannot become an external operation (mechanism:
//!   `Extract::Dispatcher::Find::Fn`).
//! - `MUST` record an unclassified predicate form as `Other`, never widen it
//!   into a prefix (mechanism: `Predicate::ProjectPredicateEnum::Other`).
//! - `MUST NOT` change behaviour or repair a discrepancy; the extraction
//!   reports what the source does (mechanism: read-only records).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Extract` owns the parse and
//!   `Project` owns the records.
//!
//! Because: the ordered domain list, each domain's predicate and each
//! domain's implemented operations are three representations of the same fact
//! and have drifted; a structural reading makes the drift visible as data.
//!
//! Schema index: `Track` declares the extraction and its records.

#[path = "Track/Extract.rs"]
pub mod Extract;

#[path = "Track/Project.rs"]
pub mod Project;
