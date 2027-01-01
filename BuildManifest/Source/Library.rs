//! # BuildManifest: the `[package]` section a build reads
//!
//! Classification (Container/Carrier/Ontology): typed value row (Atom body) -
//! the `[package].version` projection carries no Container
//! identity/status/provenance.
//!
//! ## Contract
//!
//! - `BuildManifest`: deserialises the `[package]` section of a `Cargo.toml`.
//! - `Struct::Version(&self) -> &str`: the version the manifest states.
//! - `MUST` the serde keys stay `package` and `version`.
//! - Refuses a manifest missing `package.version` when deserialisation fails
//!   (mechanism: serde `Deserialize`).
//!
//! ## Limits
//!
//! - Reads only the version; ignores every other manifest field.
//!
//! Implementation detail: `Meta` is the nested `[package]` table this
//! struct deserialises and is read by `BuildManifest` alone.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

/// The `[package]` section of a `Cargo.toml`.
#[derive(Deserialize, Debug)]
pub struct BuildManifest {
	/// The metadata within the `package` section.
	#[serde(rename = "package")]
	Package: Meta::BuildManifestMeta,
}

pub mod Version;

mod Meta;

use serde::Deserialize;
