//! # Manifest::Cargo::Entry: one dependency declaration of a `Cargo.toml`
//!
//! ## Contract
//!
//! - `Struct`: one Cargo dependency declaration: `Name`, `Section`, `Version`,
//!   `Exact` and zero-based `Line`.
//! - `Exact` is `true` when the declared version starts with `=`; `Version` is
//!   `None` when the declaration names none.
//! - `Line` MUST index the declaration's starting line in the scanned
//!   `File::Struct::Lines`.
//!
//! ## Limits
//!
//! - Does not parse a semantic version or validate `Version`; the string is
//!   kept as the file holds it.
//! - Does not rewrite the file; `SetVersion` owns the edit.
//!
//! Because: a write must reach one version token without re-serialising the
//! manifest.

/// One dependency declaration of a `Cargo.toml`.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The dependency name, as the key of the declaration.
	pub Name:String,

	/// The section header the declaration sits under.
	pub Section:String,

	/// The version string the declaration names, if it names one.
	pub Version:Option<String>,

	/// Whether the version was already pinned with a leading `=`.
	pub Exact:bool,

	/// The zero-based line the declaration starts on.
	pub Line:usize,
}
