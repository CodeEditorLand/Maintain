//! # Identity::Domain: one captured domain is its coverage
//!
//! ## What this is
//!
//! The pair every domain reduces to - how much the capture established, and the
//! digest of what it captured - held as one value: the coverage, whose
//! variants carry the digest when there is one.
//!
//! ## Why it exists
//!
//! Four domains - revision, dependency, composition, configuration - differ in
//! what they read and not in what they report, so one shape keeps them equal in
//! the record. Equality in shape is what lets a reader compare two builds
//! domain by domain and say which one moved. The digest lives inside the
//! coverage rather than beside it because a domain with no digest is not a
//! domain with an empty one: `Unresolved` has no digest at all, and the type
//! says so.
//!
//! ## What it refuses
//!
//! - An independent digest field: two fields can disagree, and `{ Digest: "",
//!   Coverage: Complete }` was exactly that disagreement.
//! - A default coverage: a domain states its own, and a domain that states
//!   nothing is a missing field rather than a `Complete`.
//! - A second shape per domain: the four domains share one type, so a reader
//!   that compares two builds compares one shape.
//!
//! Implementation detail: `Struct` is the coverage itself; `Question` and
//! `Name` name the namespace it is sealed under.

pub mod Name;

pub mod Question;

/// One captured domain: its coverage, which carries its digest when it has one.
pub type Struct = super::Coverage::Enum;
