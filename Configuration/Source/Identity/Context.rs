//! # Identity: the build identity a compilation can prove
//!
//! ## What this is
//!
//! The record a build can state about itself - the product, the declared
//! version, the source snapshot, the dependency resolution, the composition and
//! the configuration, each carrying the coverage its capture can honestly claim
//! - and the one digest, the build key, derived from that record.
//!
//! ## Why it exists
//!
//! A version is declared; a build is derived. Before this context the binary
//! printed the manifest's `0.0.1` from the debug profile and from the release
//! profile alike, so two different programs answered `--version` with the same
//! string and no consumer could tell them apart, nor name either of them in a
//! cache.
//!
//! ## What it refuses
//!
//! - A timestamp: the identity of a build does not move with the clock.
//! - An absolute path: a checkout that moved did not become another build.
//! - A silent gap: a domain the capture cannot establish says so in `Coverage`.
//! - A short digest as authority: the twelve characters a console shows are a
//!   projection, and the full digest is the only key.
//! - A second naming authority: `Product`, `Form`, `Edition`, `Evaluation`,
//!   `Version`, `Target` and `ArtifactRole` are the standard's words, and this
//!   context projects them rather than inventing a grammar of its own.
//! - An optional field: a domain that does not apply says `NotApplicable`
//!   instead of going missing, so two records always have one shape.
//! - A digest that is not a digest, a coverage that contradicts its digest, or
//!   a schema this context has not defined: each is refused where it is made or
//!   decoded, never carried.
//!
//! Exports: `Struct`, the record; its relations are the child modules.
//!
//! This file is `Context.rs` rather than `Identity.rs` for one reason: a module
//! loaded through `#[path]` resolves its children against that path's
//! directory, so the library (`Source/Library.rs`) and the build script
//! (`build.rs`) can only share this tree if its root sits inside
//! `Source/Identity/`. Both load it by path, and both resolve every child to
//! the same file. This is the documented `#[path]` exception for the shared
//! identity tree.

use serde::{Deserialize, Serialize};

pub mod Canonical;

pub mod Capture;

pub mod Configuration;

pub mod Coverage;

pub mod Dependency;

pub mod Digest;

pub mod Domain;

pub mod Error;

pub mod Evidence;

pub mod Fingerprint;

pub mod Hex;

pub mod Inventory;

pub mod Profile;

pub mod Render;

pub mod Schema;

pub mod Seal;

pub mod Snapshot;

/// The record a build states about itself.
///
/// The declared version is in the record and therefore in the fingerprint. It
/// is not there because a version changes the compilation; it is there because
/// the record itself is compiled into the artifact, so a field that must not
/// move the bytes must not be in the record at all.
///
/// The order of the fields below is the canonical order: `Canonical` serialises
/// exactly this sequence under the `Declared` profile, so a field moved in this
/// declaration moves every published vector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The schema this record was written against.
	pub Schema:Schema::Type,

	/// The product this build belongs to.
	pub Product:String,

	/// The declared compatibility version, copied from the manifest.
	pub Version:String,

	/// The source snapshot the build was made from.
	pub Revision:Coverage::Enum,

	/// The dependency resolution the build was made with.
	pub Dependency:Coverage::Enum,

	/// The selected implementations, or an explicit statement that none were.
	pub Composition:Coverage::Enum,

	/// The parameters governing the compilation.
	pub Configuration:Coverage::Enum,
}

impl Canonical::sealed::Sealed for Struct {}

impl Canonical::Value for Struct {}
