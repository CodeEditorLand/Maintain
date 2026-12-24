//! # Debug: the four facts every verb reads, printed in one pass
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot) -> Error::Result::Type<()>`: prints the root, the policy
//!   summary, the policy fields, every repository with its submodules, and the
//!   manifest counts per ecosystem.
//! - `MUST` read each fact through its owning module: `Policy::Defaults`,
//!   `Policy::Describe`, `Repository::Read::Walk::Tree`, `Repository::Gitlink::Declare::Submodules` and
//!   `Policy::Scope::Discover`.
//! - Refuses a failed load or scan by returning `Err` (mechanism: `Result` and
//!   `?`).
//!
//! ## Limits
//!
//! - Does not write, repair or judge anything: it only reads and prints.
//! - Does not print secrets: only paths, counts and policy words.
//! - Does not guarantee output order beyond the order of the underlying
//!   repository and manifest readers.
//!
//! Implementation detail: `Words`, `Repositories`, `Manifests` and `Word` are
//! the four sections `Fn` prints.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Fn;

pub mod Manifests;

pub mod Repositories;

pub mod Word;

pub mod Words;
