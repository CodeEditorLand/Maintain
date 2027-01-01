//! # Knowledge::Duplicate: two names for one thing
//!
//! ## Contract
//!
//! - `Fn::Fn(Store) -> Result<Vec<Group::DuplicateGroup>, String>`: groups
//!   published artefacts by digest through `Ask::Fn` and returns digests
//!   claimed by more than one key, each group with its keys sorted.
//! - `MUST` ignore `Digest` values equal to `absent` or empty; they are broken
//!   records, not shared content.
//! - Refuses an absent or unreadable store (mechanism: `Result<_, String>` from
//!   `Ask::Fn`).
//!
//! ## Limits
//!
//! - An existing store with no artefacts returns an empty list, not an error.
//! - Does not report a broken record whose digest is `absent`; it skips it.
//! - Group order is by each group's first key, not by digest.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Duplicate/Fn.rs"]
pub mod Fn;

#[path = "Duplicate/Group.rs"]
pub mod Group;
